import 'dart:io';

import 'package:carnine_frontend/features/maps/data/map_renderer_setting.dart';
import 'package:carnine_frontend/features/maps/domain/navigation_failure.dart';
import 'package:carnine_frontend/features/maps/presentation/lane_guidance_controller.dart';
import 'package:carnine_frontend/features/maps/presentation/map_follow_zoom_controller.dart';
import 'package:carnine_frontend/features/maps/presentation/maps_controller.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/destination_search.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/map_icon_button.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/map_status_pill.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/reroute_notice_card.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/trip_status_bar.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/traffic_pills.dart';
import 'package:carnine_frontend/features/maps/presentation/format/traffic_format.dart';
import 'package:carnine_frontend/features/maps/presentation/widgets/turn_by_turn_card.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';
import 'package:local_map/local_map.dart';

/// Maps/navigation tab: the offline map (`local_map`) with the overlays of
/// the Stitch template (`docs/stitch_car_pc/carnine_navigation_1024x600`).
///
/// Tiles are read directly from the MBTiles file (ADR-021 exception);
/// search, routes and positions come from the backend's NavigationService
/// through [MapsController].
class MapsContent extends StatelessWidget {
  const MapsContent({
    required this.controller,
    this.followZoom,
    this.laneGuidance,
    super.key,
  });

  final MapsController controller;

  /// The zoom of following the car, set in the options (#131); without one
  /// the map follows at the level in [mapConfig].
  final MapFollowZoomController? followZoom;

  /// How and from where on the lanes show, set in the options (#305);
  /// without one small in the turn card from 2 km on.
  final LaneGuidanceController? laneGuidance;

  /// Where the trip bar sits while a route is active: from the bottom of the
  /// map and, beside it, from its left and right edge.
  ///
  /// On the right it keeps 148 px free: the map credit in the corner (about
  /// 114 px wide at 11 px, 8 px from the edge) and the 24 px the bar's shadow
  /// reaches sideways - inside the shadow the credit showed doubled on the
  /// display (Michael, 2026-10-10).
  @visibleForTesting
  static const tripBarInsets = EdgeInsets.only(left: 24, right: 148, bottom: 6);

  /// The note about the next jam stands this far up: above the trip bar
  /// (about 108 high with its cancel button) and its shadow (#179).
  static const double trafficPillBottom = 124;

  /// "© OpenMapTiles © OpenStreetMap-Mitwirkende" (the library's
  /// `defaultAttributionGerman`) in three lines, broken at the hyphen, and
  /// the elevation data of the contour lines (the library's
  /// `elevationAttributionShort`, local_map 0.12.0) in three more, each no
  /// wider than "© OpenStreetMap-". The short form in the corner is enough
  /// (Michael, 2026-11-20).
  @visibleForTesting
  static const attribution =
      '© OpenMapTiles\n© OpenStreetMap-\nMitwirkende\n'
      'Höhen: EU-DEM\n(Copernicus), DGM\nÖsterreich, USGS';

  /// Contour lines from a file of their own next to the map
  /// (`contours.mbtiles`, local_map 0.12.0). Without the file the contour
  /// layers of the style stay empty at no cost; with it they show from z11
  /// (every 50 m), z13 (every 10 m) and z14 (heights). Measured on the Pi 4
  /// in the Vogelsberg: no measurable difference in stutter, about 30 MB
  /// more memory (flutter-local-map, 2026-11-20).
  @visibleForTesting
  static const extraVectorSources = {'contours': 'contours.mbtiles'};

  /// The room the route overview leaves around the route (local_map 0.8.10).
  /// Measured on jeep-pi at 1024x600 (2026-10-14): the turn card reaches
  /// down to 134 px into the map, the search field above it to 64 px, the
  /// trip bar starts 108 px above the bottom and the zoom and compass buttons
  /// 76 px from the right. With the library's 44 px all round, start and
  /// destination of a north-up overview lay under the search field and the
  /// trip bar. 160 on top leaves room for a turn card with a longer street
  /// name (150 px with the test fonts).
  @visibleForTesting
  static const overviewPadding = EdgeInsets.fromLTRB(44, 160, 80, 130);

  @visibleForTesting
  static final MapConfig mapConfig = MapConfig(
    // flutter_map unless CARNINE_MAP_RENDERER says otherwise (local_map
    // 0.13.0); the glyphs for MapLibre come with the package.
    renderer: mapRendererFrom(Platform.environment),
    maplibreGlyphs: mapGlyphsFrom(Platform.environment),
    minZoom: 8,
    maxZoom: 17,
    initialZoom: 13,
    // Following the car goes to this zoom; loading a route first shows all
    // of it, and without it following kept that zoom - half of Frankfurt on
    // the trade fair tour (Michael, 2026-10-10). The options set it (#131),
    // kept as UiState.map_follow_zoom; 16 is the default.
    followZoom: 16,
    vectorStyleAssets: const ['assets/maps/style_carnine_dark.json'],
    initialVectorStyleIndex: 0,
    // At most two new tiles are rasterized per frame. Measured on the Pi 4
    // with touchload: about half the time in long frames of all at once,
    // the map fills a little later.
    rasterTilesPerFrame: 2,
    // Rasters the tiles of the next minute along the heading in idle frames
    // (only with a fix, a heading and more than 3 m/s). Measured on the Pi 4
    // (jeep-pi, 2026-09-27): no frame over 100 ms any more, about 50 MB more
    // resident, capped by Flutter's image cache.
    prefetchAheadSeconds: 60,
    // Tiles are rendered for the map rotation rounded to 45 degree steps, so
    // with the map in the driving direction labels are never upside down
    // (at most about 37 degrees askew). Measured on the Pi 4 (jeep-pi,
    // 2026-09-30, demo drive at 15x): frames over 100 ms 0-5 instead of 0-1,
    // worst frame 98-123 ms, about 30 MB more resident.
    labelRotationStep: 45,
    // The map credit has to be readable without a tap. In three short lines in
    // the bottom right corner, beside the trip bar (tripBarInsets leaves the
    // room), instead of one long line above it. The tiles follow the
    // OpenMapTiles schema, whose licence (CC-BY 4.0) asks for its name beside
    // OpenStreetMap's (local_map 0.8.5); the wording is the library's German
    // one, only broken into lines.
    attributionText: attribution,
    extraVectorSources: extraVectorSources,
    attributionPadding: const EdgeInsets.only(right: 8, bottom: 6),
    overviewPadding: overviewPadding,
  );

  static const _layerStyle = MapLayerStyle(
    // The background layer of style_carnine_dark.json; without it the map
    // flashes light grey until the first tiles are drawn. Lighter than the
    // app's surface: the 7-inch panel swallows anything darker.
    backgroundColor: AppColors.surfaceContainer,
    routeColor: AppColors.primary,
    routeWidth: 6,
    positionColor: AppColors.primary,
    onPositionColor: AppColors.surface,
    startColor: AppColors.onSurfaceVariant,
    destinationColor: AppColors.secondary,
    highlightColor: AppColors.secondary,
  );

  Widget _mapView() {
    final zoom = followZoom;
    if (zoom == null) {
      return _mapViewWith(mapConfig);
    }
    // A new config makes the map go to the new level at once.
    return ListenableBuilder(
      listenable: zoom,
      builder: (context, child) => _mapViewWith(zoom.configFor(mapConfig)),
    );
  }

  Widget _mapViewWith(MapConfig config) {
    return MapView(
      mbtilesPath: MapsController.tilesPath(),
      config: config,
      controller: controller.map,
      layerStyle: _layerStyle,
      errorBuilder: (context, error) => _MapErrorView(error: error),
    );
  }

  @override
  Widget build(BuildContext context) {
    return Stack(
      fit: StackFit.expand,
      children: [
        ColoredBox(color: AppColors.surface, child: _mapView()),
        ListenableBuilder(
          listenable: Listenable.merge([
            controller,
            controller.map,
            ?laneGuidance,
          ]),
          builder: (context, _) =>
              _Overlays(controller: controller, laneGuidance: laneGuidance),
        ),
      ],
    );
  }
}

class _Overlays extends StatelessWidget {
  const _Overlays({required this.controller, this.laneGuidance});

  final MapsController controller;
  final LaneGuidanceController? laneGuidance;

  LocalMapController get _map => controller.map;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final progress = _map.progress;
    final next = progress?.nextManeuver;
    final toNext = progress?.distanceToNextManeuverMeters;
    final status = _statusText(l10n);
    final notice = _map.route == null
        ? null
        : rerouteNoticeFor(
            isRerouting: _map.isRerouting,
            offRoute: _map.offRoute,
            rerouteError: _map.rerouteError,
          );
    final guidance = laneGuidance;
    final laneMeters = guidance?.meters.toDouble() ?? defaultLaneGuidanceMeters;
    // Large over the map, under the search field: only for the next turn
    // that is shown, not while the notice of leaving the route is (#305).
    final largeLanes = notice == null && next != null && toNext != null
        ? guidance?.largeLanes(next, toNext)
        : null;

    return Stack(
      fit: StackFit.expand,
      children: [
        // Under the search field: the status first, the large lanes under
        // it (#305).
        if (status != null || largeLanes != null)
          Positioned(
            top: 92,
            left: 0,
            right: 0,
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                if (status != null)
                  MapStatusPill(
                    text: status.$1,
                    isError: status.$2,
                    icon: status.$2 ? Icons.warning_amber_rounded : Icons.sync,
                  ),
                if (status != null && largeLanes != null)
                  const SizedBox(height: 12),
                if (largeLanes != null) LargeLaneGuidance(lanes: largeLanes),
              ],
            ),
          ),
        // Off the route the next turn is the old route's: the notice takes
        // its place until the new route is there (#103).
        if (notice != null)
          Positioned(
            top: 16,
            left: 24,
            child: RerouteNoticeCard(notice: notice),
          )
        else if (next != null && toNext != null)
          Positioned(
            top: 16,
            left: 24,
            child: TurnByTurnCard(
              maneuver: next,
              meters: toNext,
              laneMeters: laneMeters,
              showLanes: guidance?.lanesInCard ?? true,
            ),
          ),
        Positioned(
          top: 16,
          left: 0,
          right: 0,
          child: Center(child: _search(l10n)),
        ),
        Positioned(
          right: 12,
          top: 0,
          bottom: 0,
          child: Center(child: _buttons(l10n)),
        ),
        if (_map.route != null)
          Positioned(
            left: MapsContent.tripBarInsets.left,
            right: MapsContent.tripBarInsets.right,
            bottom: MapsContent.trafficPillBottom,
            // Flush with the left end of the trip bar, out of the map's
            // middle.
            child: Align(
              alignment: Alignment.centerLeft,
              child: TrafficAheadPill(
                note: nextTrafficNote(
                  l10n,
                  _map.routeTraffic,
                  _map.progress?.traveledMeters ?? 0,
                ),
              ),
            ),
          ),
        if (controller.isRecordingTrack)
          const Positioned(top: 16, right: 12, child: RecordingPill()),
        if (_map.route != null)
          // Low enough that its shadow, cast upwards, stays clear of the map
          // credit; at bottom 20 the display showed the credit doubled
          // (Michael, 2026-10-10).
          Positioned(
            left: MapsContent.tripBarInsets.left,
            right: MapsContent.tripBarInsets.right,
            bottom: MapsContent.tripBarInsets.bottom,
            child: _tripBar(),
          )
        else if (_map.locationName case final name?)
          Positioned(
            left: 24,
            bottom: 20,
            child: MapStatusPill(text: name.label, icon: Icons.near_me),
          ),
      ],
    );
  }

  Widget _search(AppLocalizations l10n) {
    final failure = controller.searchFailure;
    String? message;
    if (failure != null) {
      message = l10n.text(AppTextKey.mapsRoutingOffline);
    } else if (controller.noResults) {
      message = l10n.text(AppTextKey.mapsSearchNoResults);
    }
    return DestinationSearch(
      locked: controller.destinationLocked,
      results: controller.results,
      searching: controller.searching,
      message: message,
      near: _map.position?.position,
      shownDestination: controller.replayDestinationName,
      onChanged: controller.search,
      onSelected: controller.selectDestination,
    );
  }

  Widget _buttons(AppLocalizations l10n) {
    final navigating = controller.navigationMode;
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        MapIconButton(
          icon: Icons.add,
          semanticLabel: l10n.text(AppTextKey.mapsZoomInSemantic),
          color: AppColors.primary,
          onTap: _map.zoomIn,
        ),
        MapIconButton(
          icon: Icons.remove,
          semanticLabel: l10n.text(AppTextKey.mapsZoomOutSemantic),
          color: AppColors.primary,
          onTap: _map.zoomOut,
        ),
        const SizedBox(height: 16),
        MapIconButton(
          icon: navigating ? Icons.navigation : Icons.explore,
          semanticLabel: l10n.text(
            navigating
                ? AppTextKey.mapsNorthUpSemantic
                : AppTextKey.mapsNavigationModeSemantic,
          ),
          color: AppColors.secondary,
          active: navigating,
          onTap: controller.toggleNavigationMode,
        ),
      ],
    );
  }

  Widget _tripBar() {
    final route = _map.route;
    final progress = _map.progress;
    final remaining = progress?.remainingMeters ?? route?.distanceMeters ?? 0;
    final traveled = progress?.traveledMeters ?? 0;
    final total = traveled + remaining;
    return TripStatusBar(
      remainingMeters: remaining,
      remainingSeconds:
          progress?.remainingSeconds ?? route?.durationSeconds ?? 0,
      share: total <= 0 ? 0 : traveled / total,
      clock: _map.position?.timestampUtc,
      delaySeconds: _map.trafficDelaySeconds,
      onCancel: controller.cancelRoute,
    );
  }

  /// Text and whether it is an error; `null` when there is nothing to say.
  (String, bool)? _statusText(AppLocalizations l10n) {
    if (!controller.backendReachable) {
      return (l10n.text(AppTextKey.mapsRoutingOffline), true);
    }
    if (_map.isRouting) {
      return (l10n.text(AppTextKey.mapsRouteCalculating), false);
    }
    final failure = controller.routeFailure;
    if (failure == null) return null;
    final key = switch (failure) {
      NavigationFailureKind.notFound => AppTextKey.mapsNoRouteFound,
      NavigationFailureKind.noPosition => AppTextKey.mapsNoPosition,
      NavigationFailureKind.offline => AppTextKey.mapsRoutingOffline,
      NavigationFailureKind.notAllowed => AppTextKey.mapsTradeFairNoDestination,
      NavigationFailureKind.unknown => AppTextKey.mapsRouteError,
    };
    return (l10n.text(key), true);
  }
}

/// Replaces the map when it cannot be drawn: no MBTiles file installed, or a
/// file or style the map cannot read. The details go to the log.
class _MapErrorView extends StatelessWidget {
  const _MapErrorView({required this.error});

  final MapError error;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final missing =
        error.category == MapErrorCategory.noMapData ||
        error.category == MapErrorCategory.mbtilesMissing;
    return ColoredBox(
      color: AppColors.surface,
      child: Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(
              missing ? Icons.map_outlined : Icons.error_outline,
              size: 64,
              color: AppColors.onSurfaceVariant,
            ),
            const SizedBox(height: 16),
            Text(
              l10n.text(
                missing
                    ? AppTextKey.mapsNoMapData
                    : AppTextKey.mapsMapUnavailable,
              ),
              textAlign: TextAlign.center,
              style: AppTextStyles.bodyLarge.copyWith(
                color: AppColors.onSurfaceVariant,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
