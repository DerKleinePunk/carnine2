import 'package:carnine_frontend/features/bluetooth/presentation/phone_player.dart';
import 'package:carnine_frontend/features/media/domain/models/media_library_track.dart';
import 'package:carnine_frontend/features/media/domain/models/media_queue.dart';
import 'package:carnine_frontend/features/media/presentation/media_controller.dart';
import 'package:carnine_frontend/features/media/presentation/models/media_view_state.dart';
import 'package:carnine_frontend/features/media/presentation/player_controller.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/media_row_tile.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/media_state_view.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/quick_action_tile.dart';
import 'package:carnine_frontend/features/media/presentation/format/duration_format.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';

class QueueSidebar extends StatelessWidget {
  const QueueSidebar({
    required this.controller,
    required this.player,
    this.phone,
    super.key,
  });

  static const Duration _animationDuration = Duration(milliseconds: 200);

  final MediaController controller;
  final PlayerController player;

  /// Set while the phone is the source (#284): the list shows just it.
  final PhonePlayer? phone;

  @override
  Widget build(BuildContext context) {
    final isExpanded = controller.isQueueExpanded;

    // The toggle handle lives in its own fixed-width rail rather than
    // floating on top of the animated edge: at 1024px wide, straddling the
    // boundary would push half the button off the collapsed (0-width) edge
    // and off the screen entirely.
    return Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SizedBox(
          width: _QueueToggleButton.width,
          child: Center(
            child: _QueueToggleButton(
              isExpanded: isExpanded,
              onTap: controller.toggleQueueExpanded,
            ),
          ),
        ),
        ClipRect(
          child: AnimatedAlign(
            duration: _animationDuration,
            curve: Curves.easeOutCubic,
            alignment: Alignment.centerLeft,
            widthFactor: isExpanded ? 1 : 0,
            child: _QueuePanel(
              controller: controller,
              player: player,
              phone: phone,
            ),
          ),
        ),
      ],
    );
  }
}

class _QueueToggleButton extends StatelessWidget {
  const _QueueToggleButton({required this.isExpanded, required this.onTap});

  static const double width = 32;
  static const double _height = 88;
  static const double _iconSize = 26;

  final bool isExpanded;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final label = isExpanded
        ? l10n.text(AppTextKey.mediaQueueCollapseSemantic)
        : l10n.text(AppTextKey.mediaQueueExpandSemantic);

    return Semantics(
      button: true,
      label: label,
      child: Material(
        color: Colors.transparent,
        child: InkWell(
          onTap: onTap,
          borderRadius: BorderRadius.circular(999),
          splashColor: AppColors.primary20,
          highlightColor: AppColors.surfaceContainerHighest,
          child: SizedBox(
            width: width,
            height: _height,
            child: Icon(
              isExpanded ? Icons.chevron_right : Icons.chevron_left,
              color: AppColors.primaryDim,
              size: _iconSize,
            ),
          ),
        ),
      ),
    );
  }
}

class _QueuePanel extends StatelessWidget {
  const _QueuePanel({
    required this.controller,
    required this.player,
    required this.phone,
  });

  static const double width = 300;

  final MediaController controller;
  final PlayerController player;
  final PhonePlayer? phone;

  @override
  Widget build(BuildContext context) {
    return ColoredBox(
      color: AppColors.surfaceContainerLow,
      child: SizedBox(
        width: width,
        child: Column(
          children: [
            const _QueueHeader(),
            Expanded(
              child: switch (phone) {
                final phone? => _PhoneSource(player: player, phone: phone),
                null => _QueueList(
                  player: player,
                  isExpanded: controller.isQueueExpanded,
                ),
              },
            ),
            _QueueQuickActions(controller: controller),
          ],
        ),
      ),
    );
  }
}

class _QueueHeader extends StatelessWidget {
  const _QueueHeader();

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return Padding(
      padding: const EdgeInsets.all(16),
      child: Text(
        l10n.text(AppTextKey.mediaQueueTitle).toUpperCase(),
        style: AppTextStyles.headlineLarge.copyWith(
          color: AppColors.onSurface,
          fontSize: 14,
          letterSpacing: 1.5,
        ),
      ),
    );
  }
}

/// The queue, scrolled so the running track is the second row: the one
/// before it stays in view above, the next ones below (#216).
///
/// It follows when the running track changes, a new queue is loaded, the
/// page opens or the queue is expanded; a list the user scrolled stays put
/// until then. Close by it glides, far off (shuffle, long lists) it jumps,
/// so the Pi does not build every row on the way.
class _QueueList extends StatefulWidget {
  const _QueueList({required this.player, required this.isExpanded});

  /// A row (60) and the gap below it (8); fixed, so the offset of any row is
  /// known without building it.
  static const double rowExtent = 68;
  static const Duration glideDuration = Duration(milliseconds: 200);

  final PlayerController player;
  final bool isExpanded;

  @override
  State<_QueueList> createState() => _QueueListState();
}

class _QueueListState extends State<_QueueList> {
  final ScrollController _scroll = ScrollController();
  int? _shownIndex;
  MediaQueue? _shownQueue;

  @override
  void initState() {
    super.initState();
    _remember();
    _scrollToActive(glide: false);
  }

  @override
  void didUpdateWidget(_QueueList oldWidget) {
    super.didUpdateWidget(oldWidget);
    final player = widget.player;
    final expanded = widget.isExpanded && !oldWidget.isExpanded;
    final newQueue = !identical(player.queue, _shownQueue);
    final newTrack = player.activeQueueIndex != _shownIndex;
    if (!expanded && !newQueue && !newTrack) {
      return;
    }
    _remember();
    _scrollToActive(glide: newTrack && !newQueue && !expanded);
  }

  void _remember() {
    _shownIndex = widget.player.activeQueueIndex;
    _shownQueue = widget.player.queue;
  }

  /// After the frame, when the list knows its length and height.
  void _scrollToActive({required bool glide}) {
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted || !_scroll.hasClients) {
        return;
      }
      final position = _scroll.position;
      final index = widget.player.activeQueueIndex ?? 0;
      final target = ((index - 1) * _QueueList.rowExtent).clamp(
        0.0,
        position.maxScrollExtent,
      );
      final distance = (target - position.pixels).abs();
      if (distance < 1) {
        return;
      }
      if (glide && distance <= position.viewportDimension) {
        _scroll.animateTo(
          target,
          duration: _QueueList.glideDuration,
          curve: Curves.easeOutCubic,
        );
      } else {
        _scroll.jumpTo(target);
      }
    });
  }

  @override
  void dispose() {
    _scroll.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final player = widget.player;
    final tracks = player.queue.tracks;
    final activeIndex = player.activeQueueIndex;

    return MediaStateView(
      state: tracks.isEmpty
          ? const MediaViewState.empty(AppTextKey.mediaQueueEmpty)
          : const MediaViewState.ready(),
      builder: (context) => ListView.builder(
        controller: _scroll,
        padding: const EdgeInsets.symmetric(horizontal: 12),
        itemExtent: _QueueList.rowExtent,
        itemCount: tracks.length,
        itemBuilder: (context, index) {
          final track = tracks[index];
          final isActive = index == activeIndex;
          return Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: MediaRowTile(
              title: track.title.toUpperCase(),
              subtitle: track.artist,
              semanticLabel: track.title,
              leadingIcon: isActive ? Icons.equalizer : Icons.music_note,
              isActive: isActive,
              trailing: _Duration(track: track),
              onTap: () => player.playQueueEntry(index),
            ),
          );
        },
      ),
    );
  }
}

/// The phone as the only, playing entry (#284); its own list is not read.
class _PhoneSource extends StatelessWidget {
  const _PhoneSource({required this.player, required this.phone});

  final PlayerController player;
  final PhonePlayer phone;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final name = player.phoneName.isNotEmpty
        ? player.phoneName
        : phone.connectedDevice;
    final source = l10n.mediaPhoneSource(name);

    return ListView(
      padding: const EdgeInsets.symmetric(horizontal: 12),
      children: [
        MediaRowTile(
          key: const ValueKey('queue-phone-source'),
          title: source.toUpperCase(),
          subtitle: phone.track.title,
          semanticLabel: source,
          leadingIcon: Icons.bluetooth_audio,
          isActive: true,
        ),
      ],
    );
  }
}

class _Duration extends StatelessWidget {
  const _Duration({required this.track});

  final MediaLibraryTrack track;

  @override
  Widget build(BuildContext context) {
    return Text(
      formatTrackDuration(track.duration),
      style: AppTextStyles.labelLarge.copyWith(
        color: AppColors.onSurfaceVariant,
        fontSize: 10,
      ),
    );
  }
}

class _QueueQuickActions extends StatelessWidget {
  const _QueueQuickActions({required this.controller});

  final MediaController controller;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return Padding(
      padding: const EdgeInsets.all(16),
      child: Row(
        children: [
          Expanded(
            child: QuickActionTile(
              icon: Icons.library_music,
              label: l10n.text(AppTextKey.mediaLibraryTitle).toUpperCase(),
              semanticLabel: l10n.text(AppTextKey.mediaLibraryTitle),
              onTap: () =>
                  controller.showLibraryAction(MediaLibraryAction.library),
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: QuickActionTile(
              icon: Icons.queue_music,
              label: l10n.text(AppTextKey.mediaCollectionsTitle).toUpperCase(),
              semanticLabel: l10n.text(AppTextKey.mediaCollectionsSemantic),
              onTap: () =>
                  controller.showLibraryAction(MediaLibraryAction.collections),
            ),
          ),
        ],
      ),
    );
  }
}
