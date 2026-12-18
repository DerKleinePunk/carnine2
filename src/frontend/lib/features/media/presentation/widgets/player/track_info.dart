import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';

/// Title, artist and a third context line under the album art.
///
/// The third line used to show album/year, which the backend contract does
/// not provide - it now shows the track's position in the current queue
/// ("Track 2 of 12" / "Single track"), resolved by the caller so this widget
/// stays a plain data-in renderer.
///
/// All three are shown as they come: a title or artist in capitals only where
/// the file or the phone has them so (#326).
class TrackInfo extends StatelessWidget {
  const TrackInfo({
    required this.title,
    required this.artist,
    required this.contextLine,
    required this.scale,
    this.highlightContext = false,
    super.key,
  });

  final String title;
  final String artist;
  final String contextLine;
  final double scale;

  /// The context line is a note that should catch the eye (#143).
  final bool highlightContext;

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        // Shrinks the title to fit one line instead of wrapping to a
        // second - a wrapped title pushes the timeline/transport controls
        // further down than this fixed-height player has room for. Never
        // truncates: FittedBox scales the whole line down until it fits,
        // it doesn't cut characters off.
        FittedBox(
          fit: BoxFit.scaleDown,
          child: Text(
            title,
            textAlign: TextAlign.center,
            maxLines: 1,
            softWrap: false,
            style: AppTextStyles.headlineLarge.copyWith(
              color: AppColors.onSurface,
              fontSize: 32 * scale,
            ),
          ),
        ),
        const SizedBox(height: 4),
        Text(
          artist,
          style: AppTextStyles.labelLarge.copyWith(
            color: AppColors.primary,
            fontWeight: FontWeight.w600,
            letterSpacing: 2,
          ),
        ),
        const SizedBox(height: 4),
        Text(
          contextLine,
          style: AppTextStyles.bodyLarge.copyWith(
            color: highlightContext
                ? AppColors.primary
                : AppColors.onSurfaceVariant,
            fontSize: 10,
          ),
        ),
      ],
    );
  }
}
