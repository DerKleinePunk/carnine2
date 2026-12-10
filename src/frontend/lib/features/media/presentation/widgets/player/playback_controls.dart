import 'package:carnine_frontend/features/bluetooth/presentation/phone_player.dart';
import 'package:carnine_frontend/features/media/domain/models/player_snapshot.dart';
import 'package:carnine_frontend/features/media/presentation/player_controller.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/control_button.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/play_pause_button.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

/// Transport controls: shuffle, previous, rewind, play/pause, forward, next,
/// repeat.
/// All of them are wired to [controller]; the +/-30s buttons seek relative
/// to where the backend is (`MediaService.Seek`).
class PlaybackControls extends StatelessWidget {
  const PlaybackControls({
    required this.controller,
    required this.scale,
    super.key,
  });

  /// What the rewind and forward buttons move, matching their icons.
  static const Duration seekStep = Duration(seconds: 30);

  static const double sideButtonSize = 48;
  static const double centerButtonSize = 80;

  /// Gap within the transport cluster (prev/seek/play/seek/next).
  static const double innerGap = 16;

  /// Gap separating shuffle/repeat from the transport cluster, so the row
  /// reads as three groups instead of seven evenly-spaced buttons.
  static const double outerGap = 34;

  static const int _sideButtonCount = 6;
  static const int _innerGapCount = 4;
  static const int _outerGapCount = 2;

  /// Total width of this row at scale 1.0 - the timeline above it is sized
  /// to match, so the bar and time labels line up with the buttons below.
  static const double totalWidth =
      sideButtonSize * _sideButtonCount +
      centerButtonSize +
      innerGap * _innerGapCount +
      outerGap * _outerGapCount;

  final PlayerController controller;
  final double scale;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final innerGapBox = SizedBox(width: innerGap * scale);
    final outerGapBox = SizedBox(width: outerGap * scale);
    final iconSize = 22 * scale;
    final buttonSize = sideButtonSize * scale;

    return Row(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        ControlButton(
          icon: Icons.shuffle,
          semanticLabel: controller.shuffleHasNoEffect
              ? '${l10n.text(AppTextKey.mediaShuffleSemantic)}, '
                    '${l10n.text(AppTextKey.mediaShuffleNoEffectHint)}'
              : l10n.text(AppTextKey.mediaShuffleSemantic),
          onTap: controller.toggleShuffle,
          size: buttonSize,
          iconSize: iconSize,
          isActive: controller.shuffleEnabled,
          isIneffective: controller.shuffleHasNoEffect,
        ),
        outerGapBox,
        ControlButton(
          icon: Icons.skip_previous,
          semanticLabel: l10n.text(AppTextKey.mediaPreviousSemantic),
          onTap: controller.previous,
          size: buttonSize,
          iconSize: iconSize,
          isEnabled: controller.canGoPrevious,
        ),
        innerGapBox,
        ControlButton(
          icon: Icons.replay_30,
          semanticLabel: l10n.text(AppTextKey.mediaRewind30Semantic),
          onTap: () => controller.seekBy(-seekStep),
          size: buttonSize,
          iconSize: iconSize,
          isEnabled: controller.canSeek,
        ),
        innerGapBox,
        PlayPauseButton(
          isPlaying: controller.isPlaying,
          // Also without a track: the backend says why nothing plays.
          isEnabled: !controller.isBusy,
          onTap: controller.togglePlayPause,
          scale: scale,
        ),
        innerGapBox,
        ControlButton(
          icon: Icons.forward_30,
          semanticLabel: l10n.text(AppTextKey.mediaForward30Semantic),
          onTap: () => controller.seekBy(seekStep),
          size: buttonSize,
          iconSize: iconSize,
          isEnabled: controller.canSeek,
        ),
        innerGapBox,
        ControlButton(
          icon: Icons.skip_next,
          semanticLabel: l10n.text(AppTextKey.mediaNextSemantic),
          onTap: controller.next,
          size: buttonSize,
          iconSize: iconSize,
          isEnabled: controller.canGoNext,
        ),
        outerGapBox,
        ControlButton(
          icon: controller.repeatMode == MediaRepeatMode.track
              ? Icons.repeat_one
              : Icons.repeat,
          semanticLabel: l10n.text(_repeatSemanticKey(controller.repeatMode)),
          onTap: controller.cycleRepeat,
          size: buttonSize,
          iconSize: iconSize,
          isActive: controller.repeatMode != MediaRepeatMode.off,
        ),
      ],
    );
  }

  static AppTextKey _repeatSemanticKey(MediaRepeatMode mode) {
    return switch (mode) {
      MediaRepeatMode.off => AppTextKey.mediaRepeatOffSemantic,
      MediaRepeatMode.queue => AppTextKey.mediaRepeatQueueSemantic,
      MediaRepeatMode.track => AppTextKey.mediaRepeatTrackSemantic,
    };
  }
}

/// The phone's buttons (#284): previous, play or pause, next. It knows no
/// shuffle, repeat or seeking over Bluetooth, so those are left out.
class PhonePlaybackControls extends StatelessWidget {
  const PhonePlaybackControls({
    required this.phone,
    required this.scale,
    super.key,
  });

  final PhonePlayer phone;
  final double scale;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final gap = SizedBox(width: PlaybackControls.outerGap * scale);
    final iconSize = 22 * scale;
    final buttonSize = PlaybackControls.sideButtonSize * scale;

    return Row(
      key: const ValueKey('phone-controls'),
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        ControlButton(
          icon: Icons.skip_previous,
          semanticLabel: l10n.text(AppTextKey.mediaPreviousSemantic),
          onTap: phone.previous,
          size: buttonSize,
          iconSize: iconSize,
          isEnabled: !phone.busy,
        ),
        gap,
        PlayPauseButton(
          isPlaying: phone.isPlaying,
          isEnabled: !phone.busy,
          onTap: phone.togglePlayPause,
          scale: scale,
        ),
        gap,
        ControlButton(
          icon: Icons.skip_next,
          semanticLabel: l10n.text(AppTextKey.mediaNextSemantic),
          onTap: phone.next,
          size: buttonSize,
          iconSize: iconSize,
          isEnabled: !phone.busy,
        ),
      ],
    );
  }
}
