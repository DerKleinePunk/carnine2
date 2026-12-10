import 'package:carnine_frontend/features/bluetooth/presentation/phone_player.dart';
import 'package:carnine_frontend/features/media/presentation/audio_controller.dart';
import 'package:carnine_frontend/features/media/presentation/player_controller.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/album_art.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/playback_controls.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/player_timeline.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/track_info.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/volume_control.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/material.dart';

class PlayerCore extends StatelessWidget {
  const PlayerCore({
    required this.controller,
    required this.audio,
    required this.isQueueExpanded,
    this.phone,
    super.key,
  });

  /// Growth applied to the player's core elements when the queue sidebar is
  /// collapsed and the extra width would otherwise sit empty. Kept modest so
  /// there's still room for the vertical margin below, on the fixed 600px
  /// display height.
  static const double _expandedScale = 1.1;
  static const Duration _animationDuration = Duration(milliseconds: 200);
  static const double _gap = 16;

  /// Album art base size (at scale 1.0). Deliberately smaller than a "hero"
  /// player would use - with the volume row added below the transport
  /// controls, the full stack (art, track info, timeline, controls, volume)
  /// must still fit the fixed 600px height without scrolling.
  static const double _albumArtSize = 190;

  /// Clamps text scaling within the player core to 1.3x. This is a
  /// deliberate, documented deviation from the feature's 200% target: the
  /// player is a fixed-height, template-locked, glanceable safety surface,
  /// while the list-based screens scale fully instead.
  static const double _maxTextScale = 1.3;

  final PlayerController controller;
  final AudioController audio;
  final bool isQueueExpanded;

  /// Set while the phone is the source (#284): its track, its progress and
  /// its buttons instead of the own music's; the volume stays.
  final PhonePlayer? phone;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final scale = isQueueExpanded ? 1.0 : _expandedScale;
    final track = controller.currentTrack;
    final phone = this.phone;

    return MediaQuery.withClampedTextScaling(
      maxScaleFactor: _maxTextScale,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 40, vertical: 12),
        // On a smaller window or with the player's clamped text scale still
        // not leaving enough room (e.g. 800x480), the content scrolls
        // instead of overflowing - the fixed 1024x600 layout itself is
        // untouched, this is purely a safety net for tighter viewports.
        child: LayoutBuilder(
          builder: (context, constraints) {
            return SingleChildScrollView(
              child: ConstrainedBox(
                constraints: BoxConstraints(minHeight: constraints.maxHeight),
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    if (phone != null)
                      AlbumArt(
                        key: const ValueKey('phone-album-art'),
                        size: _albumArtSize * scale,
                        placeholderIcon: Icons.bluetooth_audio,
                      )
                    else
                      AlbumArt(
                        size: _albumArtSize * scale,
                        coverArt: controller.currentTrackCoverArt,
                      ),
                    const SizedBox(height: _gap),
                    if (phone != null)
                      TrackInfo(
                        title: _orUnknown(
                          phone.track.title,
                          l10n.text(AppTextKey.mediaUnknownTitle),
                        ),
                        artist: _orUnknown(
                          phone.track.artist,
                          l10n.text(AppTextKey.mediaUnknownArtist),
                        ),
                        contextLine: _phoneLine(l10n, phone),
                        scale: scale,
                      )
                    else
                      TrackInfo(
                        title:
                            track?.title ??
                            l10n.text(AppTextKey.mediaUnknownTitle),
                        artist:
                            track?.artist ??
                            l10n.text(AppTextKey.mediaUnknownArtist),
                        contextLine: controller.showsModeHint
                            ? l10n.text(AppTextKey.mediaShuffleNoEffectHint)
                            : _contextLine(l10n),
                        highlightContext: controller.showsModeHint,
                        scale: scale,
                      ),
                    const SizedBox(height: _gap),
                    AnimatedContainer(
                      duration: _animationDuration,
                      curve: Curves.easeOutCubic,
                      constraints: BoxConstraints(
                        maxWidth: PlaybackControls.totalWidth * scale,
                      ),
                      child: PlayerTimeline(
                        position: phone?.position ?? controller.position,
                        duration: phone?.duration ?? controller.duration,
                      ),
                    ),
                    const SizedBox(height: _gap),
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      child: phone != null
                          ? PhonePlaybackControls(phone: phone, scale: scale)
                          : PlaybackControls(
                              controller: controller,
                              scale: scale,
                            ),
                    ),
                    const SizedBox(height: _gap),
                    ConstrainedBox(
                      constraints: BoxConstraints(
                        maxWidth: PlaybackControls.totalWidth * scale,
                      ),
                      child: VolumeControl(controller: audio),
                    ),
                  ],
                ),
              ),
            );
          },
        ),
      ),
    );
  }

  static String _orUnknown(String value, String unknown) =>
      value.isEmpty ? unknown : value;

  /// "Handy (S23+) · Album": where the sound comes from, and the album when
  /// the phone names it.
  String _phoneLine(AppLocalizations l10n, PhonePlayer phone) {
    final name = controller.phoneName.isNotEmpty
        ? controller.phoneName
        : phone.connectedDevice;
    final source = l10n.mediaPhoneSource(name);
    final album = phone.track.album;
    return album.isEmpty ? source : '$source · $album';
  }

  String _contextLine(AppLocalizations l10n) {
    if (!controller.hasTrack) {
      return l10n.text(AppTextKey.mediaNothingPlaying);
    }

    final index = controller.activeQueueIndex;
    final count = controller.queue.tracks.length;
    if (index == null || count <= 1) {
      return l10n.text(AppTextKey.mediaSingleTrackLine);
    }

    return l10n.mediaQueuePositionLine(index: index + 1, count: count);
  }
}
