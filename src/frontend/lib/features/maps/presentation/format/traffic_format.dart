/// Traffic on the route as the page writes it (#179): the delay under the
/// arrival and the note about the next jam or closure.
library;

import 'package:carnine_frontend/features/maps/presentation/format/route_format.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:flutter/painting.dart';
import 'package:local_map/local_map.dart';

/// "4 h 49 min" from the value/unit pairs of [formatRouteDuration].
String joinDuration(List<(String, String)> parts) =>
    parts.map((part) => '${part.$1} ${part.$2}').join(' ');

/// "+12 min Stau" for a delay of [seconds]; `null` without one.
String? trafficDelayNote(AppLocalizations l10n, int seconds) {
  if (seconds <= 0) {
    return null;
  }
  return l10n.trafficDelay(joinDuration(formatRouteDuration(seconds)));
}

/// The colour local_map draws a span of [severity] in.
Color trafficColor(TrafficSeverity severity) => switch (severity) {
  TrafficSeverity.light => AppColors.trafficLight,
  TrafficSeverity.moderate => AppColors.trafficModerate,
  TrafficSeverity.heavy => AppColors.trafficHeavy,
  TrafficSeverity.closed => AppColors.trafficClosed,
};

/// The next jam or closure ahead, ready to show.
class TrafficNote {
  const TrafficNote({required this.text, required this.severity});

  final String text;
  final TrafficSeverity severity;
}

/// How far ahead a jam is named: 10 km plus its length, so that an exit
/// usually lies in between for driving round it, longer jams earlier.
const double trafficNoticeBaseMeters = 10000;

/// The most a jam is named ahead, and always for a closure.
const double trafficNoticeMaxMeters = 25000;

/// Slow traffic is not worth driving round: named only shortly before.
const double trafficNoticeLightMeters = 3000;

/// From how far ahead [span] is named in the pill.
double trafficNoticeMeters(RouteTrafficSpan span) => switch (span.severity) {
  TrafficSeverity.closed => trafficNoticeMaxMeters,
  TrafficSeverity.light => trafficNoticeLightMeters,
  _ => (trafficNoticeBaseMeters + span.lengthMeters).clamp(
    0,
    trafficNoticeMaxMeters,
  ),
};

/// The first span ahead of [traveledMeters] that is near enough to name, or
/// the one the car is in. A far jam does not hide a nearer closure behind
/// slow traffic: each span is measured against its own distance.
RouteTrafficSpan? _spanToName(RouteTraffic traffic, double traveledMeters) {
  final ahead =
      traffic.spans.where((s) => s.endMeters > traveledMeters).toList()
        ..sort((a, b) => a.startMeters.compareTo(b.startMeters));
  for (final span in ahead) {
    final toStart = span.startMeters - traveledMeters;
    if (toStart <= trafficNoticeMeters(span)) {
      return span;
    }
  }
  return null;
}

/// What lies ahead of [traveledMeters] on the route: "Stau in 4,2 km · 3,1 km
/// lang · +8 min", "Sperrung in 4,2 km", inside a jam "Im Stau, noch 1,2 km".
/// The loss is left out when the source gives none. `null` with nothing
/// ahead near enough ([trafficNoticeMeters]).
TrafficNote? nextTrafficNote(
  AppLocalizations l10n,
  RouteTraffic? traffic,
  double traveledMeters,
) {
  final span = traffic == null ? null : _spanToName(traffic, traveledMeters);
  if (span == null) {
    return null;
  }
  String distance(double meters) {
    final (value, unit) = formatRouteDistance(
      meters,
      decimalSeparator: l10n.decimalSeparator,
    );
    return '$value $unit';
  }

  final String text;
  if (traveledMeters >= span.startMeters) {
    text = l10n.trafficInJam(distance(span.endMeters - traveledMeters));
  } else if (span.severity == TrafficSeverity.closed) {
    text = l10n.trafficClosedAhead(distance(span.startMeters - traveledMeters));
  } else {
    final delay = span.delaySeconds;
    text = [
      l10n.trafficJamAhead(distance(span.startMeters - traveledMeters)),
      l10n.trafficLength(distance(span.lengthMeters)),
      if (delay > 0) '+${joinDuration(formatRouteDuration(delay))}',
    ].join(' · ');
  }
  return TrafficNote(text: text, severity: span.severity);
}
