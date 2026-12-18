import 'package:carnine_frontend/features/maps/data/map_renderer_setting.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:local_map/local_map.dart';

void main() {
  group('mapRendererFrom', () {
    test('without the setting the map stays with flutter_map', () {
      expect(mapRendererFrom(const {}), MapRenderer.flutterMap);
    });

    test('maplibre, auto and flutterMap are taken, in any case', () {
      expect(
        mapRendererFrom(const {'CARNINE_MAP_RENDERER': 'maplibre'}),
        MapRenderer.maplibre,
      );
      expect(
        mapRendererFrom(const {'CARNINE_MAP_RENDERER': ' MapLibre '}),
        MapRenderer.maplibre,
      );
      expect(
        mapRendererFrom(const {'CARNINE_MAP_RENDERER': 'auto'}),
        MapRenderer.auto,
      );
      expect(
        mapRendererFrom(const {'CARNINE_MAP_RENDERER': 'flutterMap'}),
        MapRenderer.flutterMap,
      );
    });

    test('an unknown value keeps flutter_map', () {
      expect(
        mapRendererFrom(const {'CARNINE_MAP_RENDERER': 'vulkan'}),
        MapRenderer.flutterMap,
      );
      expect(
        mapRendererFrom(const {'CARNINE_MAP_RENDERER': ''}),
        MapRenderer.flutterMap,
      );
    });
  });

  group('mapGlyphsFrom', () {
    test('takes the URL as given', () {
      const url = 'file:///opt/carnine/frontend/glyphs/{fontstack}/{range}.pbf';
      expect(mapGlyphsFrom(const {'CARNINE_MAP_GLYPHS': url}), url);
    });

    test('nothing or blank keeps the style own glyphs', () {
      expect(mapGlyphsFrom(const {}), isNull);
      expect(mapGlyphsFrom(const {'CARNINE_MAP_GLYPHS': '  '}), isNull);
    });
  });
}
