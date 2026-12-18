import 'package:local_map/local_map.dart';

/// How the map is drawn, from `CARNINE_MAP_RENDERER` (a systemd drop-in on
/// the Pi, `run_wsl.sh` in the WSL): `flutterMap` (default), `maplibre` or
/// `auto`, case-insensitive. Anything else keeps flutter_map. The options
/// switch for it is #261 (0.25.0).
///
/// With `maplibre` or `auto` local_map falls back to flutter_map by itself
/// when the MapLibre view cannot run here, for both with a `[local_map]` line
/// in the log (missing library since local_map 0.13.1).
MapRenderer mapRendererFrom(Map<String, String> environment) =>
    switch (environment['CARNINE_MAP_RENDERER']?.trim().toLowerCase()) {
      'maplibre' => MapRenderer.maplibre,
      'auto' => MapRenderer.auto,
      _ => MapRenderer.flutterMap,
    };

/// The glyphs (label fonts) for the MapLibre map, from `CARNINE_MAP_GLYPHS`:
/// a URL with `{fontstack}` and `{range}`. The package ships them and the
/// start script `carnine-frontend` sets it; `null` keeps the style's own.
String? mapGlyphsFrom(Map<String, String> environment) {
  final glyphs = environment['CARNINE_MAP_GLYPHS']?.trim();
  return glyphs == null || glyphs.isEmpty ? null : glyphs;
}
