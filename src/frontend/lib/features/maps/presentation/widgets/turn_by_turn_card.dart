import 'package:carnine_frontend/features/maps/presentation/format/route_format.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/maneuver_icon.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';
import 'package:local_map/local_map.dart';

/// The lanes before a maneuver show from this distance on unless the
/// options say otherwise (#159, #305). Enough on the motorway to move over
/// in time; in town the lanes come only just before the junction anyway.
const defaultLaneGuidanceMeters = 2000.0;

/// The lanes to show for the maneuver, or `null`: none within [within]
/// meters, or none of them right. Valhalla sometimes names lanes without
/// marking one, and grey arrows alone help nobody.
List<RoutingLane>? lanesToShow(
  RoutingManeuver maneuver,
  double meters, {
  double within = defaultLaneGuidanceMeters,
}) {
  final lanes = maneuver.lanes;
  if (meters > within || !lanes.any((l) => l.valid)) return null;
  return lanes;
}

/// Next maneuver with distance, from the library's [RouteProgress]; within
/// [laneMeters] the lanes below it, the right ones bright (#159). Without
/// [showLanes] they are shown large over the map instead (#305).
class TurnByTurnCard extends StatelessWidget {
  const TurnByTurnCard({
    required this.maneuver,
    required this.meters,
    this.laneMeters = defaultLaneGuidanceMeters,
    this.showLanes = true,
    super.key,
  });

  final RoutingManeuver maneuver;
  final double meters;
  final double laneMeters;
  final bool showLanes;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final (value, unit) = formatRouteDistance(
      meters,
      decimalSeparator: l10n.decimalSeparator,
    );
    // Street name if the router has one, else the whole instruction.
    final names = maneuver.streetNames;
    final target = names.isNotEmpty ? names.first : maneuver.instruction;
    final lanes = showLanes
        ? lanesToShow(maneuver, meters, within: laneMeters)
        : null;

    return Container(
      // No wider with lanes: the search field starts 10 px to the right.
      width: 220,
      padding: const EdgeInsets.all(16),
      decoration: _decoration,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Icon(
                maneuverIcon(maneuver.type),
                color: AppColors.primary,
                size: 36,
                shadows: const [
                  Shadow(color: AppColors.primary40, blurRadius: 8),
                ],
              ),
              const Spacer(),
              _Distance(value: value, unit: unit),
            ],
          ),
          const SizedBox(height: 8),
          Text(
            l10n.text(AppTextKey.mapsNextTurnLabel).toUpperCase(),
            style: AppTextStyles.kineticSubtitle.copyWith(
              color: AppColors.onSurfaceVariant,
              fontSize: 10,
            ),
          ),
          const SizedBox(height: 2),
          Text(
            target,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: AppTextStyles.headlineLarge.copyWith(
              color: AppColors.onSurface,
              fontSize: 18,
            ),
          ),
          if (lanes != null) ...[
            const SizedBox(height: 12),
            _Lanes(
              key: const ValueKey('turn-lanes'),
              lanes: lanes,
              laneWidth: 40,
              height: 44,
              alignment: Alignment.centerLeft,
            ),
          ],
        ],
      ),
    );
  }

  static const _decoration = BoxDecoration(
    color: AppColors.surfaceContainerHigh,
    borderRadius: BorderRadius.all(Radius.circular(8)),
    border: Border(left: BorderSide(color: AppColors.primary, width: 4)),
    boxShadow: [
      BoxShadow(color: Colors.black45, blurRadius: 24, offset: Offset(0, 10)),
    ],
  );
}

class _Distance extends StatelessWidget {
  const _Distance({required this.value, required this.unit});

  final String value;
  final String unit;

  @override
  Widget build(BuildContext context) {
    return RichText(
      text: TextSpan(
        style: AppTextStyles.headlineLarge.copyWith(
          color: AppColors.onSurface,
          fontSize: 22,
        ),
        children: [
          TextSpan(text: '$value '),
          TextSpan(
            text: unit,
            style: AppTextStyles.bodyLarge.copyWith(
              color: AppColors.onSurfaceVariant,
              fontWeight: FontWeight.w300,
            ),
          ),
        ],
      ),
    );
  }
}

/// The lanes large over the map (#305), the right ones bright: 64 px a
/// lane, scaled down to the search field's width from seven lanes on.
class LargeLaneGuidance extends StatelessWidget {
  const LargeLaneGuidance({required this.lanes, super.key});

  final List<RoutingLane> lanes;

  /// As wide as the search field above it at most.
  static const double maxWidth = 420;
  static const double laneWidth = 64;

  @override
  Widget build(BuildContext context) {
    return ConstrainedBox(
      constraints: const BoxConstraints(maxWidth: maxWidth),
      child: DecoratedBox(
        decoration: const BoxDecoration(
          color: AppColors.surfaceContainerHigh,
          borderRadius: BorderRadius.all(Radius.circular(8)),
          boxShadow: [
            BoxShadow(
              color: Colors.black45,
              blurRadius: 24,
              offset: Offset(0, 10),
            ),
          ],
        ),
        child: Padding(
          padding: const EdgeInsets.all(10),
          child: _Lanes(
            key: const ValueKey('large-lanes'),
            lanes: lanes,
            laneWidth: laneWidth,
            height: 70,
            alignment: Alignment.center,
          ),
        ),
      ),
    );
  }
}

/// The library's lane arrows in our colours, scaled down where they do not
/// fit. Read out as how many lanes are right.
class _Lanes extends StatelessWidget {
  const _Lanes({
    required this.lanes,
    required this.laneWidth,
    required this.height,
    required this.alignment,
    super.key,
  });

  final List<RoutingLane> lanes;
  final double laneWidth;
  final double height;
  final Alignment alignment;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final anyActive = lanes.any((l) => l.active);
    final right = lanes.where((l) => anyActive ? l.active : l.valid).length;

    return Semantics(
      label: l10n.lanesSemantic(count: right, total: lanes.length),
      excludeSemantics: true,
      child: FittedBox(
        fit: BoxFit.scaleDown,
        alignment: alignment,
        child: LaneGuidance(
          lanes: lanes,
          laneWidth: laneWidth,
          height: height,
          validColor: AppColors.primary,
          invalidColor: AppColors.outlineVariant,
          backgroundColor: AppColors.surfaceContainerHighest,
        ),
      ),
    );
  }
}
