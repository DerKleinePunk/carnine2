import 'package:flutter/material.dart';

class AppColors {
  // Primary Colors
  static const Color primary = Color(0xFF81ECFF);
  static const Color primaryDim = Color(0xFF00D4EC);
  static const Color primaryFixed = Color(0xFF00E3FD);
  static const Color primaryFixedDim = Color(0xFF00D4EC);
  static const Color onPrimary = Color(0xFF005762);
  static const Color onPrimaryFixed = Color(0xFF003840);
  static const Color onPrimaryFixedVariant = Color(0xFF005762);
  static const Color onPrimaryContainer = Color(0xFF004D57);

  // Secondary Colors
  static const Color secondary = Color(0xFFFF51FA);
  static const Color secondaryDim = Color(0xFFFF51FA);
  static const Color secondaryFixed = Color(0xFFFFBDF3);
  static const Color secondaryFixedDim = Color(0xFFFFA6F3);
  static const Color secondaryContainer = Color(0xFFA900A9);
  static const Color onSecondary = Color(0xFF400040);
  static const Color onSecondaryFixed = Color(0xFF620061);
  static const Color onSecondaryFixedVariant = Color(0xFF920091);
  static const Color onSecondaryContainer = Color(0xFFFFF5F9);

  // Tertiary Colors
  static const Color tertiary = Color(0xFF759AFF);
  static const Color tertiaryDim = Color(0xFF156AFF);
  static const Color tertiaryFixed = Color(0xFF92AEFF);
  static const Color tertiaryFixedDim = Color(0xFF7DA0FF);
  static const Color tertiaryContainer = Color(0xFF0266FF);
  static const Color onTertiary = Color(0xFF001C53);
  static const Color onTertiaryFixed = Color(0xFF001441);
  static const Color onTertiaryFixedVariant = Color(0xFF003388);
  static const Color onTertiaryContainer = Color(0xFFFFFFFF);

  // Error Colors
  static const Color error = Color(0xFFFF716C);
  static const Color errorDim = Color(0xFFD7383B);
  static const Color errorContainer = Color(0xFF9F0519);
  static const Color onError = Color(0xFF490006);
  static const Color onErrorContainer = Color(0xFFFFA8A3);

  // Surface Colors
  static const Color surface = Color(0xFF0E0E0E);
  static const Color surfaceDim = Color(0xFF0E0E0E);
  static const Color surfaceBright = Color(0xFF2C2C2C);
  static const Color surfaceContainerLowest = Color(0xFF000000);
  static const Color surfaceContainerLow = Color(0xFF131313);
  static const Color surfaceContainer = Color(0xFF191919);
  static const Color surfaceContainerHigh = Color(0xFF1F1F1F);
  static const Color surfaceContainerHighest = Color(0xFF262626);
  static const Color surfaceVariant = Color(0xFF262626);
  static const Color onSurface = Color(0xFFFFFFFF);
  static const Color onSurfaceVariant = Color(0xFFABABAB);
  static const Color inverseSurface = Color(0xFFF9F9F9);
  static const Color inverseOnSurface = Color(0xFF555555);

  // Outline Colors
  static const Color outline = Color(0xFF757575);
  static const Color outlineVariant = Color(0xFF484848);

  // Opacity Variants
  static const Color primary40 = Color(0x6681ECFF); // 40% opacity
  static const Color primary20 = Color(0x3381ECFF); // 20% opacity
  static const Color secondary40 = Color(0x66FF51FA); // 40% opacity
  static const Color secondary20 = Color(0x33FF51FA); // 20% opacity
  static const Color tertiary40 = Color(0x66759AFF); // 40% opacity
  static const Color tertiary20 = Color(0x33759AFF); // 20% opacity
  static const Color outlineVariant20 = Color(0x33484848); // 20% opacity
  // Dims the page behind a warning that has to be confirmed.
  static const Color scrim = Color(0xCC000000); // 80% opacity

  // Traffic on the route (#179): the colors local_map draws the spans in, so
  // the notes beside the map match them.
  static const Color trafficLight = Color(0xFFF2C200); // slow, < 5 min
  static const Color trafficModerate = Color(0xFFF07F00); // jam, >= 5 min
  static const Color trafficHeavy = Color(0xFFD32F2F); // >= 15 min, standstill
  static const Color trafficClosed = Color(0xFF6A1B1B); // closed
}
