import 'dart:async';

import 'package:carnine_frontend/core/widgets/mini_switch.dart';
import 'package:carnine_frontend/features/maps/data/lane_guidance_store.dart';
import 'package:carnine_frontend/features/maps/domain/track_recording.dart';
import 'package:carnine_frontend/features/maps/presentation/lane_guidance_controller.dart';
import 'package:carnine_frontend/features/maps/presentation/map_follow_zoom_controller.dart';
import 'package:carnine_frontend/features/maps/presentation/traffic_controller.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/follow_zoom_tab.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/settings_choice_button.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';

/// The tab "Karte" of the map settings: traffic from the internet (#179),
/// the lane guidance (#305), recording the drive (#35) and the zoom of
/// following the car (#131), one block under the other, in that order. A block whose controller is missing
/// (tests, no backend) is left out; the tab scrolls when they do not fit.
class MapTab extends StatelessWidget {
  const MapTab({
    this.traffic,
    this.laneGuidance,
    this.recording,
    this.followZoom,
    super.key,
  });

  final TrafficController? traffic;
  final LaneGuidanceController? laneGuidance;
  final TrackRecording? recording;
  final MapFollowZoomController? followZoom;

  /// There is at least one block to show.
  bool get hasContent =>
      traffic != null ||
      laneGuidance != null ||
      recording != null ||
      followZoom != null;

  static const double _gap = 12;

  @override
  Widget build(BuildContext context) {
    final trafficController = traffic;
    final recordingSource = recording;
    final zoom = followZoom;
    final lanes = laneGuidance;
    final blocks = [
      if (trafficController != null)
        _TrafficBlock(controller: trafficController),
      if (lanes != null) _LaneGuidanceBlock(controller: lanes),
      if (recordingSource != null) _RecordingBlock(recording: recordingSource),
      if (zoom != null) FollowZoomTab(controller: zoom),
    ];

    return SingleChildScrollView(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          for (final (index, block) in blocks.indexed) ...[
            if (index > 0) const SizedBox(height: _gap),
            block,
          ],
        ],
      ),
    );
  }
}

/// "Verkehrsmeldungen (Internet)": off until the user turns it on, because
/// it is the only part of CarNine that sends requests out of the car.
class _TrafficBlock extends StatelessWidget {
  const _TrafficBlock({required this.controller});

  final TrafficController controller;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return ListenableBuilder(
      listenable: controller,
      builder: (context, _) {
        final errorKey = controller.errorKey;
        return SettingsSwitchBlock(
          key: const ValueKey('settings-traffic'),
          icon: Icons.traffic,
          title: l10n.text(AppTextKey.settingsTrafficTitle),
          description: l10n.text(AppTextKey.settingsTrafficDescription),
          isOn: controller.enabled,
          onTap: () => unawaited(controller.setEnabled(!controller.enabled)),
          error: errorKey == null ? null : l10n.text(errorKey),
        );
      },
    );
  }
}

/// "Spuranzeige" (#305): small in the turn card or large over the map, and
/// from how far before the maneuver. Each choice shows on the map at once.
class _LaneGuidanceBlock extends StatelessWidget {
  const _LaneGuidanceBlock({required this.controller});

  final LaneGuidanceController controller;

  static String _distance(int meters) =>
      meters >= 1000 ? '${meters ~/ 1000} km' : '$meters m';

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return ListenableBuilder(
      listenable: controller,
      builder: (context, _) {
        final errorKey = controller.errorKey;
        final sizeLabel = l10n.text(AppTextKey.settingsLaneGuidanceSize);
        final fromLabel = l10n.text(AppTextKey.settingsLaneGuidanceFrom);

        Widget sizeButton(LaneGuidanceSize size, AppTextKey key) {
          final label = l10n.text(key);
          return Expanded(
            child: SettingsChoiceButton(
              key: ValueKey('lane-size-${size.name}'),
              label: label,
              semanticLabel: '$sizeLabel $label',
              isSelected: controller.size == size,
              onTap: () => unawaited(controller.setSize(size)),
            ),
          );
        }

        return DecoratedBox(
          key: const ValueKey('settings-lane-guidance'),
          decoration: BoxDecoration(
            color: AppColors.surfaceContainer,
            borderRadius: BorderRadius.circular(8),
            border: Border.all(color: AppColors.primary20),
          ),
          child: Padding(
            padding: const EdgeInsets.fromLTRB(20, 16, 20, 14),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    const Icon(
                      Icons.fork_right,
                      color: AppColors.primary,
                      size: 34,
                    ),
                    const SizedBox(width: 14),
                    Expanded(
                      child: Text(
                        l10n.text(AppTextKey.settingsLaneGuidanceTitle),
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: AppTextStyles.headlineLarge.copyWith(
                          color: AppColors.onSurface,
                          fontSize: 18,
                        ),
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 8),
                Text(
                  l10n.text(AppTextKey.settingsLaneGuidanceDescription),
                  style: _small,
                ),
                const SizedBox(height: 12),
                Text(sizeLabel, style: _label),
                const SizedBox(height: 6),
                Row(
                  children: [
                    sizeButton(
                      LaneGuidanceSize.small,
                      AppTextKey.settingsLaneGuidanceSmall,
                    ),
                    const SizedBox(width: 12),
                    sizeButton(
                      LaneGuidanceSize.large,
                      AppTextKey.settingsLaneGuidanceLarge,
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                Text(fromLabel, style: _label),
                const SizedBox(height: 6),
                Row(
                  children: [
                    for (final (index, meters)
                        in LaneGuidanceController.meterChoices.indexed) ...[
                      if (index > 0) const SizedBox(width: 12),
                      Expanded(
                        child: SettingsChoiceButton(
                          key: ValueKey('lane-meters-$meters'),
                          label: _distance(meters),
                          semanticLabel: '$fromLabel ${_distance(meters)}',
                          isSelected: controller.meters == meters,
                          onTap: () => unawaited(controller.setMeters(meters)),
                        ),
                      ),
                    ],
                  ],
                ),
                if (errorKey != null) ...[
                  const SizedBox(height: 8),
                  Text(
                    l10n.text(errorKey),
                    style: _small.copyWith(color: AppColors.error),
                  ),
                ],
              ],
            ),
          ),
        );
      },
    );
  }

  static final TextStyle _small = AppTextStyles.bodyLarge.copyWith(
    color: AppColors.onSurfaceVariant,
    fontSize: 12,
  );

  static final TextStyle _label = AppTextStyles.bodyLarge.copyWith(
    color: AppColors.onSurfaceVariant,
    fontSize: 14,
    fontWeight: FontWeight.w600,
  );
}

/// "Fahrt aufzeichnen": the switch, and under it the file being written or
/// that nothing is. Grey without a recording folder.
class _RecordingBlock extends StatefulWidget {
  const _RecordingBlock({required this.recording});

  final TrackRecording recording;

  @override
  State<_RecordingBlock> createState() => _RecordingBlockState();
}

class _RecordingBlockState extends State<_RecordingBlock> {
  static const Duration _errorDuration = Duration(seconds: 4);

  bool _failed = false;
  Timer? _errorTimer;

  @override
  void dispose() {
    _errorTimer?.cancel();
    super.dispose();
  }

  Future<void> _toggle() async {
    final recording = widget.recording;
    final done = await recording.setTrackRecording(
      enabled: !recording.trackRecordingEnabled,
    );
    if (!mounted || done) {
      return;
    }
    _errorTimer?.cancel();
    setState(() => _failed = true);
    _errorTimer = Timer(_errorDuration, () {
      if (mounted) {
        setState(() => _failed = false);
      }
    });
  }

  /// The line under the switch: the file, why nothing is written, or that
  /// it cannot be used.
  static String _status(AppLocalizations l10n, TrackRecording recording) {
    if (!recording.trackRecordingAvailable) {
      return l10n.text(AppTextKey.settingsTrackUnavailable);
    }
    final file = recording.trackFile;
    if (!recording.trackRecordingEnabled) {
      return l10n.text(AppTextKey.settingsTrackIdle);
    }
    if (file.isNotEmpty) {
      return l10n.trackWriting(file.split('/').last);
    }
    return l10n.text(
      recording.trackFromReplay
          ? AppTextKey.settingsTrackReplay
          : AppTextKey.settingsTrackIdle,
    );
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final recording = widget.recording;

    return ListenableBuilder(
      listenable: recording,
      builder: (context, _) {
        final available = recording.trackRecordingAvailable;
        return SettingsSwitchBlock(
          key: const ValueKey('settings-recording'),
          icon: Icons.route,
          title: l10n.text(AppTextKey.settingsTrackTitle),
          description: l10n.text(AppTextKey.settingsTrackDescription),
          status: _status(l10n, recording),
          isOn: recording.trackRecordingEnabled,
          isAvailable: available,
          onTap: () => unawaited(_toggle()),
          error: _failed ? l10n.text(AppTextKey.mediaCommandFailed) : null,
        );
      },
    );
  }
}

/// A block with a switch: icon, title, description, an optional status line
/// and an error that comes and goes. The whole block toggles, like the
/// switch of the announcements; without [isAvailable] it is grey and inert.
class SettingsSwitchBlock extends StatelessWidget {
  const SettingsSwitchBlock({
    required this.icon,
    required this.title,
    required this.description,
    required this.isOn,
    required this.onTap,
    this.status,
    this.error,
    this.isAvailable = true,
    super.key,
  });

  final IconData icon;
  final String title;
  final String description;
  final String? status;
  final String? error;
  final bool isOn;
  final bool isAvailable;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final lit = isAvailable && isOn;
    final statusText = status;
    final errorText = error;

    return Semantics(
      button: true,
      toggled: lit,
      enabled: isAvailable,
      label: title,
      value: statusText ?? description,
      excludeSemantics: true,
      child: Material(
        color: AppColors.surfaceContainer,
        borderRadius: BorderRadius.circular(8),
        child: InkWell(
          onTap: isAvailable ? onTap : null,
          borderRadius: BorderRadius.circular(8),
          splashColor: AppColors.primary20,
          child: DecoratedBox(
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(8),
              border: Border.all(
                color: lit ? AppColors.primary : AppColors.outlineVariant20,
              ),
            ),
            child: Padding(
              padding: const EdgeInsets.fromLTRB(20, 16, 20, 14),
              child: Row(
                children: [
                  Icon(
                    icon,
                    color: isAvailable ? AppColors.primary : AppColors.outline,
                    size: 34,
                  ),
                  const SizedBox(width: 14),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          title,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          style: AppTextStyles.headlineLarge.copyWith(
                            color: isAvailable
                                ? AppColors.onSurface
                                : AppColors.onSurfaceVariant,
                            fontSize: 18,
                          ),
                        ),
                        const SizedBox(height: 4),
                        Text(
                          description,
                          style: AppTextStyles.bodyLarge.copyWith(
                            color: AppColors.onSurfaceVariant,
                            fontSize: 12,
                          ),
                        ),
                        if (statusText != null) ...[
                          const SizedBox(height: 6),
                          Text(
                            statusText,
                            maxLines: 2,
                            overflow: TextOverflow.ellipsis,
                            style: AppTextStyles.bodyLarge.copyWith(
                              color: lit
                                  ? AppColors.primary
                                  : AppColors.onSurfaceVariant,
                              fontSize: 12,
                              fontWeight: FontWeight.w700,
                            ),
                          ),
                        ],
                        if (errorText != null) ...[
                          const SizedBox(height: 6),
                          Text(
                            errorText,
                            style: AppTextStyles.bodyLarge.copyWith(
                              color: AppColors.error,
                              fontSize: 12,
                            ),
                          ),
                        ],
                      ],
                    ),
                  ),
                  const SizedBox(width: 12),
                  MiniSwitch(isOn: isOn, isAvailable: isAvailable),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
