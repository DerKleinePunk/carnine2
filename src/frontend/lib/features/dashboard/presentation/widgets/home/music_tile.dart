import 'dart:async';

import 'package:carnine_frontend/features/bluetooth/presentation/phone_player.dart';
import 'package:carnine_frontend/features/dashboard/presentation/widgets/home/home_tile.dart';
import 'package:carnine_frontend/features/media/presentation/media_controller.dart';
import 'package:carnine_frontend/features/media/presentation/player_controller.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/album_art.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/control_button.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/play_pause_button.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';

/// The music tile of the start page (#94): cover, title, artist, progress and
/// the buttons previous, play or pause, and next. A tap anywhere else opens
/// the Medien page. Without a track it says so and skipping is grey; play
/// asks the backend. A message of the player (#252: nothing to play) stands
/// under the title for as long as the player shows it.
///
/// While the backend plays the connected phone (#284), the tile shows the
/// phone's track with a Bluetooth symbol, and its buttons go to the phone.
class MusicTile extends StatelessWidget {
  const MusicTile({
    required this.controller,
    required this.onTap,
    this.phone,
    super.key,
  });

  final MediaController controller;
  final VoidCallback onTap;
  final PhonePlayer? phone;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final player = controller.player;
    final phone = this.phone;

    return ListenableBuilder(
      listenable: phone == null ? player : Listenable.merge([player, phone]),
      builder: (context, _) => HomeTile(
        title: l10n.text(AppTextKey.homeMusicTitle),
        onTap: onTap,
        child: phone != null && phone.isSourceOf(player)
            ? _PhonePlayer(player: player, phone: phone)
            : _Player(player: player),
      ),
    );
  }
}

/// The artist, "Medien öffnen" without a track, or a message of the player.
class _SubLine extends StatelessWidget {
  const _SubLine({required this.player});

  final PlayerController player;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final track = player.currentTrack;
    final message = player.transientMessageKey;
    if (message != null) {
      return Text(
        l10n.text(message),
        key: const ValueKey('music-tile-message'),
        maxLines: 2,
        overflow: TextOverflow.ellipsis,
        style: AppTextStyles.labelLarge.copyWith(
          color: AppColors.error,
          fontSize: 13,
        ),
      );
    }
    return Text(
      track?.artist ?? l10n.text(AppTextKey.homeMusicOpenMedia),
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
      style: AppTextStyles.labelLarge.copyWith(
        color: track == null ? AppColors.onSurfaceVariant : AppColors.primary,
        fontSize: 13,
      ),
    );
  }
}

class _Player extends StatelessWidget {
  const _Player({required this.player});

  final PlayerController player;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final track = player.currentTrack;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Expanded(
          child: Row(
            children: [
              AlbumArt(size: 72, coverArt: player.currentTrackCoverArt),
              const SizedBox(width: 14),
              Expanded(
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      track?.title ?? l10n.text(AppTextKey.mediaNothingPlaying),
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: AppTextStyles.headlineLarge.copyWith(
                        color: AppColors.onSurface,
                        fontSize: 18,
                      ),
                    ),
                    const SizedBox(height: 2),
                    _SubLine(player: player),
                  ],
                ),
              ),
            ],
          ),
        ),
        const SizedBox(height: 10),
        _Progress(value: track == null ? 0 : player.progress),
        const SizedBox(height: 10),
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceEvenly,
          children: [
            ControlButton(
              icon: Icons.skip_previous,
              semanticLabel: l10n.text(AppTextKey.mediaPreviousSemantic),
              onTap: () => unawaited(player.previous()),
              size: 48,
              iconSize: 26,
              isEnabled: player.canGoPrevious,
            ),
            PlayPauseButton(
              isPlaying: player.isPlaying,
              // Also without a track: the backend says why nothing plays.
              isEnabled: !player.isBusy,
              onTap: () => unawaited(player.togglePlayPause()),
              scale: 0.7,
            ),
            ControlButton(
              icon: Icons.skip_next,
              semanticLabel: l10n.text(AppTextKey.mediaNextSemantic),
              onTap: () => unawaited(player.next()),
              size: 48,
              iconSize: 26,
              isEnabled: player.canGoNext,
            ),
          ],
        ),
      ],
    );
  }
}

/// The phone as the source: its track and buttons, a Bluetooth symbol
/// instead of the cover.
class _PhonePlayer extends StatelessWidget {
  const _PhonePlayer({required this.player, required this.phone});

  final PlayerController player;
  final PhonePlayer phone;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final track = phone.track;
    final error = phone.errorKey;
    final name = player.phoneName.isNotEmpty
        ? player.phoneName
        : phone.connectedDevice;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Expanded(
          child: Row(
            children: [
              const AlbumArt(
                key: ValueKey('music-tile-phone'),
                size: 72,
                placeholderIcon: Icons.bluetooth_audio,
              ),
              const SizedBox(width: 14),
              Expanded(
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      track.title.isEmpty
                          ? l10n.text(AppTextKey.mediaUnknownTitle)
                          : track.title,
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: AppTextStyles.headlineLarge.copyWith(
                        color: AppColors.onSurface,
                        fontSize: 18,
                      ),
                    ),
                    const SizedBox(height: 2),
                    Text(
                      error != null
                          ? l10n.text(error)
                          : track.artist.isEmpty
                          ? l10n.mediaPhoneSource(name)
                          : track.artist,
                      key: error != null
                          ? const ValueKey('music-tile-message')
                          : null,
                      maxLines: error != null ? 2 : 1,
                      overflow: TextOverflow.ellipsis,
                      style: AppTextStyles.labelLarge.copyWith(
                        color: error != null
                            ? AppColors.error
                            : AppColors.primary,
                        fontSize: 13,
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
        const SizedBox(height: 10),
        _Progress(value: phone.progress),
        const SizedBox(height: 10),
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceEvenly,
          children: [
            ControlButton(
              icon: Icons.skip_previous,
              semanticLabel: l10n.text(AppTextKey.mediaPreviousSemantic),
              onTap: () => unawaited(phone.previous()),
              size: 48,
              iconSize: 26,
              isEnabled: !phone.busy,
            ),
            PlayPauseButton(
              isPlaying: phone.isPlaying,
              isEnabled: !phone.busy,
              onTap: () => unawaited(phone.togglePlayPause()),
              scale: 0.7,
            ),
            ControlButton(
              icon: Icons.skip_next,
              semanticLabel: l10n.text(AppTextKey.mediaNextSemantic),
              onTap: () => unawaited(phone.next()),
              size: 48,
              iconSize: 26,
              isEnabled: !phone.busy,
            ),
          ],
        ),
      ],
    );
  }
}

/// How far the track has come; only shows, does not seek.
class _Progress extends StatelessWidget {
  const _Progress({required this.value});

  final double value;

  @override
  Widget build(BuildContext context) {
    return ClipRRect(
      borderRadius: BorderRadius.circular(2),
      child: LinearProgressIndicator(
        value: value.clamp(0.0, 1.0),
        minHeight: 4,
        color: AppColors.primary,
        backgroundColor: AppColors.surfaceContainerHighest,
      ),
    );
  }
}
