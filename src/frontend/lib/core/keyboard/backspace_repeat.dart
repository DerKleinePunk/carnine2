/// One stage of holding ⌫ (#309): from how long into the repeating on, how
/// often it deletes, and whether a word instead of a character.
typedef BackspaceStage = ({Duration from, Duration every, bool word});

/// When holding ⌫ deletes what (#309): the first character at once on
/// press, then after [holdDelay] ever faster, at last word by word, as other
/// keyboards do. Kept together here to be tuned on the device.
abstract final class BackspaceRepeat {
  /// How long ⌫ is held before it repeats.
  static const Duration holdDelay = Duration(milliseconds: 500);

  /// The stages, counted from the start of the repeating, that is
  /// [holdDelay] after the press: 0.5 s, 1.5 s and 2.5 s into the hold.
  /// Words come slower than characters: a word at 20 ms could not be
  /// stopped in time.
  static const List<BackspaceStage> stages = [
    (from: Duration.zero, every: Duration(milliseconds: 80), word: false),
    (
      from: Duration(seconds: 1),
      every: Duration(milliseconds: 40),
      word: false,
    ),
    (
      from: Duration(seconds: 2),
      every: Duration(milliseconds: 150),
      word: true,
    ),
  ];

  /// The stage for [repeating] into the repeating.
  static BackspaceStage stageAt(Duration repeating) {
    var current = stages.first;
    for (final stage in stages) {
      if (repeating >= stage.from) {
        current = stage;
      }
    }
    return current;
  }
}
