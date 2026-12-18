import 'package:carnine_frontend/features/bluetooth/presentation/phone_player.dart';
import 'package:carnine_frontend/features/media/presentation/audio_controller.dart';
import 'package:carnine_frontend/features/media/presentation/library_controller.dart';
import 'package:carnine_frontend/features/media/presentation/media_controller.dart';
import 'package:carnine_frontend/features/media/presentation/player_controller.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/audio_event_banner.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/collections/collections_page.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/create/playlist_create_page.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/library/library_page.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/media_connection_banner.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/media_tools_missing_banner.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/player_page.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/usb_import_banner.dart';
import 'package:flutter/material.dart';

/// Media player screen based on the 1024x600 Stitch media player template.
///
/// A thin shell: swipe handling, page switching between the player and its
/// library-action sub-pages, and the connection-loss banner. All actual
/// content lives in `widgets/player/` and `widgets/collections/`, driven by
/// [MediaController] and its player/library/playlist sub-controllers.
class MediaContent extends StatefulWidget {
  const MediaContent({this.controller, this.phone, super.key});

  final MediaController? controller;

  /// The connected phone; while the backend plays it, the player shows it
  /// (#284).
  final PhonePlayer? phone;

  @override
  State<MediaContent> createState() => _MediaContentState();
}

class _MediaContentState extends State<MediaContent> {
  /// Minimum fling speed (logical px/s) before a horizontal drag counts as a
  /// deliberate swipe rather than an incidental touch-move.
  static const double _swipeVelocityThreshold = 200;

  static const Duration _pageSwitchDuration = Duration(milliseconds: 180);

  late final MediaController _controller =
      widget.controller ?? MediaController();

  bool get _ownsController => widget.controller == null;

  @override
  void initState() {
    super.initState();
    _controller.start();
  }

  @override
  void dispose() {
    if (_ownsController) {
      _controller.dispose();
    }

    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: _controller,
      builder: (context, child) {
        final libraryAction = _controller.openLibraryAction;
        final isOffline =
            _controller.connection == MediaConnectionStatus.offline;

        return Column(
          children: [
            if (isOffline) MediaConnectionBanner(onRetry: _controller.retryNow),
            if (!isOffline) _AudioEventBannerSlot(audio: _controller.audio),
            if (!isOffline)
              _PlayerMessageBannerSlot(player: _controller.player),
            if (!isOffline)
              if (widget.phone case final phone?)
                _PhoneMessageBannerSlot(phone: phone),
            if (!isOffline)
              _MediaToolsMissingBannerSlot(library: _controller.library),
            if (!isOffline) _UsbImportBannerSlot(library: _controller.library),
            Expanded(
              child: GestureDetector(
                behavior: HitTestBehavior.translucent,
                onHorizontalDragEnd: _handleSwipe,
                child: AnimatedSwitcher(
                  duration: _pageSwitchDuration,
                  child: switch (libraryAction) {
                    null => PlayerPage(
                      key: const ValueKey('media-player'),
                      controller: _controller,
                      phone: widget.phone,
                    ),
                    MediaLibraryAction.create => PlaylistCreatePage(
                      key: const ValueKey('media-create'),
                      playlists: _controller.playlists,
                      onBack: _controller.closeLibraryAction,
                      onCreated: () => _controller.showLibraryAction(
                        MediaLibraryAction.collections,
                      ),
                    ),
                    MediaLibraryAction.library => LibraryPage(
                      key: const ValueKey('media-library'),
                      library: _controller.library,
                      player: _controller.player,
                      onBack: _controller.closeLibraryAction,
                    ),
                    MediaLibraryAction.collections => CollectionsPage(
                      key: const ValueKey('media-collections'),
                      controller: _controller,
                      library: _controller.library,
                      player: _controller.player,
                      playlists: _controller.playlists,
                      onBack: _controller.closeLibraryAction,
                    ),
                  },
                ),
              ),
            ),
          ],
        );
      },
    );
  }

  /// Swiping right-to-left opens the queue sidebar, left-to-right closes it.
  /// Only meaningful on the player page - the collections/create pages don't
  /// have a queue sidebar to toggle.
  void _handleSwipe(DragEndDetails details) {
    if (_controller.openLibraryAction != null) {
      return;
    }

    final velocity = details.primaryVelocity ?? 0;
    if (velocity < -_swipeVelocityThreshold && !_controller.isQueueExpanded) {
      _controller.toggleQueueExpanded();
    } else if (velocity > _swipeVelocityThreshold &&
        _controller.isQueueExpanded) {
      _controller.toggleQueueExpanded();
    }
  }
}

/// Isolates the [AudioController] subscription to just the banner, so a
/// volume/audio-event change doesn't rebuild the whole media screen.
class _AudioEventBannerSlot extends StatelessWidget {
  const _AudioEventBannerSlot({required this.audio});

  final AudioController audio;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: audio,
      builder: (context, child) {
        final key = audio.bannerKey;
        if (key == null) {
          return const SizedBox.shrink();
        }
        return AudioEventBanner(
          messageKey: key,
          onDismiss: audio.dismissBanner,
        );
      },
    );
  }
}

/// A failed player command (#32). The controller set the message all along,
/// but nothing showed it, so a button that failed just "did nothing".
class _PlayerMessageBannerSlot extends StatelessWidget {
  const _PlayerMessageBannerSlot({required this.player});

  final PlayerController player;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: player,
      builder: (context, child) {
        final key = player.transientMessageKey;
        if (key == null) {
          return const SizedBox.shrink();
        }
        return AudioEventBanner(
          key: const ValueKey('player-message-banner'),
          messageKey: key,
          onDismiss: player.dismissTransientMessage,
          isError: true,
        );
      },
    );
  }
}

/// A button for the phone that failed (#284), like [_PlayerMessageBannerSlot].
class _PhoneMessageBannerSlot extends StatelessWidget {
  const _PhoneMessageBannerSlot({required this.phone});

  final PhonePlayer phone;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: phone,
      builder: (context, child) {
        final key = phone.errorKey;
        if (key == null) {
          return const SizedBox.shrink();
        }
        return AudioEventBanner(
          key: const ValueKey('phone-message-banner'),
          messageKey: key,
          onDismiss: phone.dismissError,
          isError: true,
        );
      },
    );
  }
}

class _MediaToolsMissingBannerSlot extends StatelessWidget {
  const _MediaToolsMissingBannerSlot({required this.library});

  final LibraryController library;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: library,
      builder: (context, child) {
        if (!library.mediaToolsMissing) {
          return const SizedBox.shrink();
        }
        return MediaToolsMissingBanner(
          onRescan: library.rescan,
          isScanning: library.isScanning,
        );
      },
    );
  }
}

/// Isolates the [LibraryController] subscription to just the banner, so a
/// search/rescan update elsewhere doesn't rebuild the whole media screen.
class _UsbImportBannerSlot extends StatelessWidget {
  const _UsbImportBannerSlot({required this.library});

  final LibraryController library;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: library,
      builder: (context, child) {
        final prompt = library.pendingImport;
        if (prompt == null) {
          return const SizedBox.shrink();
        }
        return UsbImportBanner(
          sourceLabel: prompt.sourceLabel,
          matchingFiles: prompt.matchingFiles,
          onAccept: library.acceptPendingImport,
          onDismiss: library.dismissPendingImport,
        );
      },
    );
  }
}
