import 'dart:async';

import 'package:carnine_frontend/core/keyboard/on_screen_text_field.dart';
import 'package:carnine_frontend/features/maps/presentation/format/route_format.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';
import 'package:latlong2/latlong.dart' show Distance;
import 'package:local_map/local_map.dart';

/// Destination search on the on-screen keyboard, with the hits below.
///
/// Owns its [TextEditingController] so the page's 1 Hz rebuilds (position
/// updates) never reset the text. The microphone of the template is left
/// out until there is voice input.
class DestinationSearch extends StatefulWidget {
  const DestinationSearch({
    required this.results,
    required this.searching,
    required this.onChanged,
    required this.onSelected,
    this.message,
    this.near,
    this.shownDestination,
    this.locked = false,
    super.key,
  });

  /// How long the note on a tap into the locked field stays.
  static const Duration lockedNoteDuration = Duration(seconds: 4);

  final List<GeocoderResult> results;
  final bool searching;

  /// Own position, for the distance in each row; none without a fix.
  final LatLng? near;
  final ValueChanged<String> onChanged;
  final ValueChanged<GeocoderResult> onSelected;

  /// Shown under the field instead of hits, e.g. "no results".
  final String? message;

  /// The end point of the route the device drives on its own (trade fair, the
  /// replay): the field shows it like a chosen destination (#127). `null` when
  /// the route is gone, and the field is empty again.
  final String? shownDestination;

  /// Trade fair mode with the tour driving (#174): the field shows its text
  /// grey and opens no keyboard; a tap says why for a few seconds.
  final bool locked;

  @override
  State<DestinationSearch> createState() => _DestinationSearchState();
}

class _DestinationSearchState extends State<DestinationSearch> {
  final TextEditingController _text = TextEditingController();

  /// Set while the text is changed by the page, not by the user: that is no
  /// search.
  bool _quiet = false;

  /// The note on a tap into the locked field is on screen.
  bool _showsLockedNote = false;
  Timer? _lockedNoteTimer;

  @override
  void initState() {
    super.initState();
    final name = widget.shownDestination;
    if (name != null) {
      _text.text = name;
    }
  }

  @override
  void didUpdateWidget(DestinationSearch oldWidget) {
    super.didUpdateWidget(oldWidget);
    final name = widget.shownDestination;
    final before = oldWidget.shownDestination;
    if (name == before) {
      return;
    }
    if (name != null) {
      _setQuietly(name);
    } else if (_text.text == before) {
      // Only what the page wrote: a destination typed or picked since stays.
      _setQuietly('');
    }
  }

  void _setQuietly(String text) {
    _quiet = true;
    _text.text = text;
    _quiet = false;
  }

  @override
  void dispose() {
    _lockedNoteTimer?.cancel();
    _text.dispose();
    super.dispose();
  }

  void _showLockedNote() {
    _lockedNoteTimer?.cancel();
    setState(() => _showsLockedNote = true);
    _lockedNoteTimer = Timer(DestinationSearch.lockedNoteDuration, () {
      if (mounted) {
        setState(() => _showsLockedNote = false);
      }
    });
  }

  void _select(GeocoderResult place) {
    _text.text = place.name;
    FocusScope.of(context).unfocus();
    widget.onSelected(place);
  }

  void _clear() {
    _text.clear();
    widget.onChanged('');
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    if (widget.locked) {
      return _locked(l10n);
    }
    return SizedBox(
      width: 420,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          DecoratedBox(
            decoration: _fieldDecoration,
            child: OnScreenTextField(
              controller: _text,
              onChanged: (query) {
                if (!_quiet) {
                  widget.onChanged(query);
                }
              },
              semanticLabel: l10n.text(AppTextKey.mapsSearchSemantic),
              hintText: l10n.text(AppTextKey.mapsSearchPlaceholder),
              prefixIcon: const Icon(Icons.search, color: AppColors.primary),
              suffixIcon: _clearButton(l10n),
            ),
          ),
          if (widget.searching ||
              widget.results.isNotEmpty ||
              widget.message != null)
            _Results(
              results: widget.results,
              searching: widget.searching,
              message: widget.message,
              near: widget.near,
              onSelected: _select,
            ),
        ],
      ),
    );
  }

  /// The field as it looks while it is locked: what it shows, grey, with a
  /// lock; a tap brings the note instead of the keyboard.
  Widget _locked(AppLocalizations l10n) {
    final text = _text.text;
    return SizedBox(
      width: 420,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Semantics(
            button: true,
            label: l10n.text(AppTextKey.mapsSearchSemantic),
            value: text,
            hint: l10n.text(AppTextKey.mapsTradeFairNoDestination),
            excludeSemantics: true,
            child: Material(
              color: Colors.transparent,
              child: InkWell(
                key: const ValueKey('destination-locked'),
                onTap: _showLockedNote,
                borderRadius: BorderRadius.circular(28),
                child: DecoratedBox(
                  decoration: _lockedDecoration,
                  child: SizedBox(
                    height: 56,
                    child: Row(
                      children: [
                        const SizedBox(width: 14),
                        const Icon(
                          Icons.lock_outline,
                          color: AppColors.outline,
                        ),
                        const SizedBox(width: 12),
                        Expanded(
                          child: Text(
                            text.isEmpty
                                ? l10n.text(AppTextKey.mapsSearchPlaceholder)
                                : text,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: AppTextStyles.bodyLarge.copyWith(
                              color: AppColors.onSurfaceVariant,
                            ),
                          ),
                        ),
                        const SizedBox(width: 16),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ),
          if (_showsLockedNote)
            _Results(
              results: const [],
              searching: false,
              message: l10n.text(AppTextKey.mapsTradeFairNoDestination),
              near: null,
              onSelected: (_) {},
            ),
        ],
      ),
    );
  }

  Widget _clearButton(AppLocalizations l10n) {
    return ValueListenableBuilder<TextEditingValue>(
      valueListenable: _text,
      builder: (context, value, _) {
        if (value.text.isEmpty) return const SizedBox.shrink();
        return IconButton(
          tooltip: l10n.text(AppTextKey.mapsSearchClearSemantic),
          icon: const Icon(Icons.close, color: AppColors.onSurfaceVariant),
          onPressed: _clear,
        );
      },
    );
  }

  static final _lockedDecoration = BoxDecoration(
    color: AppColors.surfaceContainer,
    borderRadius: BorderRadius.circular(28),
    border: Border.all(color: AppColors.outlineVariant20),
  );

  static final _fieldDecoration = BoxDecoration(
    color: AppColors.surfaceContainerHigh,
    borderRadius: BorderRadius.circular(28),
    border: Border.all(color: AppColors.primary20),
    boxShadow: const [
      BoxShadow(color: Colors.black45, blurRadius: 20, offset: Offset(0, 8)),
    ],
  );
}

class _Results extends StatelessWidget {
  const _Results({
    required this.results,
    required this.searching,
    required this.message,
    required this.near,
    required this.onSelected,
  });

  /// Rows at the in-vehicle touch minimum.
  static const double _rowHeight = 76;

  final List<GeocoderResult> results;
  final bool searching;
  final String? message;
  final LatLng? near;
  final ValueChanged<GeocoderResult> onSelected;

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: const EdgeInsets.only(top: 8),
      constraints: const BoxConstraints(maxHeight: _rowHeight * 4),
      decoration: BoxDecoration(
        color: AppColors.surfaceContainerHigh,
        borderRadius: BorderRadius.circular(16),
      ),
      clipBehavior: Clip.antiAlias,
      child: _content(),
    );
  }

  Widget _content() {
    if (searching && results.isEmpty) {
      return const SizedBox(
        height: _rowHeight,
        child: Center(
          child: CircularProgressIndicator(color: AppColors.primary),
        ),
      );
    }
    final text = message;
    if (results.isEmpty && text != null) {
      return SizedBox(
        height: _rowHeight,
        child: Center(
          child: Text(
            text,
            style: AppTextStyles.bodyLarge.copyWith(
              color: AppColors.onSurfaceVariant,
            ),
          ),
        ),
      );
    }
    return ListView.builder(
      shrinkWrap: true,
      padding: EdgeInsets.zero,
      itemExtent: _rowHeight,
      itemCount: results.length,
      itemBuilder: (context, i) => _ResultRow(
        place: results[i],
        near: near,
        onTap: () => onSelected(results[i]),
      ),
    );
  }
}

class _ResultRow extends StatelessWidget {
  const _ResultRow({
    required this.place,
    required this.near,
    required this.onTap,
  });

  final GeocoderResult place;
  final LatLng? near;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final detail = _line(l10n);
    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: onTap,
        splashColor: AppColors.primary20,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 20),
          child: Row(
            children: [
              Icon(_icon(place.type), color: AppColors.primary, size: 22),
              const SizedBox(width: 16),
              Expanded(
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      place.name,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: AppTextStyles.bodyLarge.copyWith(
                        color: AppColors.onSurface,
                      ),
                    ),
                    Text(
                      detail,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: AppTextStyles.labelLarge.copyWith(
                        color: AppColors.onSurfaceVariant,
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  /// "Straße · Alsfeld · 3,2 km": without the area the thousand
  /// Hauptstraßen could not be told apart.
  String _line(AppLocalizations l10n) {
    final from = near;
    final String distance;
    if (from == null) {
      distance = '';
    } else {
      final (value, unit) = formatRouteDistance(
        const Distance()(from, place.location),
        decimalSeparator: l10n.decimalSeparator,
      );
      distance = '$value $unit';
    }
    return [
      l10n.text(_typeKey(place)),
      ?place.area,
      if (distance.isNotEmpty) distance,
    ].join(' · ');
  }

  static AppTextKey _typeKey(GeocoderResult place) => switch (place.type) {
    _ when place.isRegion => AppTextKey.mapsTypeRegion,
    'poi' => AppTextKey.mapsTypePoi,
    'mountain_peak' => AppTextKey.mapsTypePeak,
    'water_name' => AppTextKey.mapsTypeWater,
    'transportation_name' => AppTextKey.mapsTypeStreet,
    _ => AppTextKey.mapsTypePlace,
  };

  static IconData _icon(String type) => switch (type) {
    'poi' => Icons.place,
    'mountain_peak' => Icons.terrain,
    'water_name' => Icons.water,
    'transportation_name' => Icons.add_road,
    _ => Icons.location_city,
  };
}
