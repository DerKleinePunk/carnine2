import 'package:carnine_frontend/features/maps/presentation/format/traffic_format.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';

/// The next jam or closure on the route, above the trip bar (#179): a dot
/// in the colour the map draws it in, and the text. Nothing without [note].
class TrafficAheadPill extends StatelessWidget {
  const TrafficAheadPill({required this.note, super.key});

  final TrafficNote? note;

  @override
  Widget build(BuildContext context) {
    final shown = note;
    if (shown == null) {
      return const SizedBox.shrink();
    }
    final color = trafficColor(shown.severity);

    return Semantics(
      liveRegion: true,
      label: shown.text,
      excludeSemantics: true,
      child: Container(
        key: const ValueKey('traffic-ahead'),
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
        decoration: BoxDecoration(
          color: AppColors.surfaceContainerHigh,
          borderRadius: BorderRadius.circular(999),
          border: Border.all(color: color),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Container(
              width: 12,
              height: 12,
              decoration: BoxDecoration(shape: BoxShape.circle, color: color),
            ),
            const SizedBox(width: 10),
            Flexible(
              child: Text(
                shown.text,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: AppTextStyles.labelLarge.copyWith(
                  color: AppColors.onSurface,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// "REC" in the corner of the map while the drive is written to a file
/// (#35).
class RecordingPill extends StatelessWidget {
  const RecordingPill({super.key});

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return Semantics(
      label: l10n.text(AppTextKey.mapsRecordingSemantic),
      excludeSemantics: true,
      child: Container(
        key: const ValueKey('recording'),
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
        decoration: BoxDecoration(
          color: AppColors.surfaceContainerHigh,
          borderRadius: BorderRadius.circular(999),
          border: Border.all(color: AppColors.error),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Container(
              width: 10,
              height: 10,
              decoration: const BoxDecoration(
                shape: BoxShape.circle,
                color: AppColors.error,
              ),
            ),
            const SizedBox(width: 6),
            Text(
              l10n.text(AppTextKey.mapsRecording),
              style: AppTextStyles.labelLarge.copyWith(
                color: AppColors.error,
                fontSize: 12,
                fontWeight: FontWeight.w700,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
