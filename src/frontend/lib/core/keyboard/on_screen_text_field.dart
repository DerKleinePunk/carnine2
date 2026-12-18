import 'dart:async';

import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';

import 'keyboard_layout.dart';
import 'on_screen_keyboard_controller.dart';
import 'on_screen_keyboard_scope.dart';

/// Reusable text-entry field bound to the app-wide on-screen keyboard.
///
/// Renders like a normal Material text field but never opens Flutter's
/// platform text-input/IME channel (`readOnly: true`) - on focus it
/// registers [controller] with the ambient [OnScreenKeyboardScope], and the
/// root-mounted keyboard panel writes into it directly. `controller` stays
/// owned by the caller, exactly like a bare [TextField].
class OnScreenTextField extends StatefulWidget {
  const OnScreenTextField({
    required this.controller,
    required this.semanticLabel,
    this.hintText,
    this.autofocus = false,
    this.maxLength,
    this.obscureText = false,
    this.onChanged,
    this.onSubmitted,
    this.prefixIcon,
    this.suffixIcon,
    this.keyboardLayer = KeyboardLayer.letters,
    super.key,
  });

  final TextEditingController controller;
  final String semanticLabel;
  final String? hintText;
  final bool autofocus;

  /// Enforced by the on-screen keyboard itself (see
  /// [OnScreenKeyboardController.insertCharacter]), not by [TextField]'s own
  /// `inputFormatters` pipeline - this field never goes through that. Also
  /// passed to [TextField] so its standard "x/maxLength" counter still
  /// shows.
  final int? maxLength;

  /// Masks entered characters with dots, for password-style fields.
  final bool obscureText;
  final ValueChanged<String>? onChanged;
  final ValueChanged<String>? onSubmitted;
  final Widget? prefixIcon;
  final Widget? suffixIcon;

  /// The layer the keyboard opens on: digits for a number field.
  final KeyboardLayer keyboardLayer;

  @override
  State<OnScreenTextField> createState() => _OnScreenTextFieldState();
}

class _OnScreenTextFieldState extends State<OnScreenTextField> {
  late final FocusNode _focusNode = FocusNode()
    ..addListener(_handleFocusChange);

  // Cached in didChangeDependencies(), not looked up in dispose(): by then
  // this element is unmounting and InheritedWidget lookups are no longer
  // valid on its context.
  OnScreenKeyboardController? _keyboardController;

  /// The text [OnScreenTextField.onChanged] knows about.
  late String _reportedText;

  @override
  void initState() {
    super.initState();
    // Set now, not lazily: read first inside the listener it would already
    // hold the new text.
    _reportedText = widget.controller.text;
    widget.controller.addListener(_handleTextChange);
    if (widget.autofocus) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) {
          _focusNode.requestFocus();
        }
      });
    }
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _keyboardController = OnScreenKeyboardScope.of(context);
  }

  @override
  void dispose() {
    widget.controller.removeListener(_handleTextChange);

    final keyboardController = _keyboardController;
    final fieldController = widget.controller;
    if (keyboardController != null) {
      // Deferred to a microtask: this field can be disposed as part of the
      // very frame that's tearing down its own subtree (e.g. submitting and
      // navigating away in one step). Calling notifyListeners() -
      // releaseKeyboard's close() does, to slide the panel away - while the
      // framework is still finalizing that frame is illegal ("widget tree
      // was locked"). By the next microtask the frame is done and it's safe.
      scheduleMicrotask(
        () => keyboardController.releaseKeyboard(fieldController),
      );
    }

    _focusNode
      ..removeListener(_handleFocusChange)
      ..dispose();
    super.dispose();
  }

  void _handleTextChange() {
    // The controller also notifies when only the selection or the
    // composing range changes - a tap into the field moves the cursor. Only
    // a new text is an input, as with TextField.onChanged (#211).
    final text = widget.controller.text;
    if (text == _reportedText) {
      return;
    }
    _reportedText = text;
    widget.onChanged?.call(text);
  }

  void _handleFocusChange() {
    final scope = _keyboardController;
    if (scope == null) {
      return;
    }

    if (_focusNode.hasFocus) {
      scope.requestKeyboard(
        controller: widget.controller,
        focusNode: _focusNode,
        onSubmitted: widget.onSubmitted,
        maxLength: widget.maxLength,
        layer: widget.keyboardLayer,
        obscureText: widget.obscureText,
      );
    } else {
      scope.releaseKeyboard(widget.controller);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Semantics(
      textField: true,
      label: widget.semanticLabel,
      child: DecoratedBox(
        decoration: BoxDecoration(
          color: AppColors.surfaceContainerLowest,
          borderRadius: BorderRadius.circular(8),
        ),
        child: TextField(
          controller: widget.controller,
          focusNode: _focusNode,
          readOnly: true,
          showCursor: true,
          obscureText: widget.obscureText,
          // Deliberately using TextField's default onTapOutside (desktop
          // platforms unfocus on any outside tap) rather than suppressing
          // it: that's exactly what should close the keyboard when the user
          // taps elsewhere on screen. It does NOT fire for taps on the
          // keyboard panel itself, because KeyboardPanel joins the same
          // TextFieldTapRegion group (see keyboard_panel.dart) - so a key
          // tap is "inside" this field's region, not outside it.
          style: AppTextStyles.bodyLarge.copyWith(color: AppColors.onSurface),
          maxLength: widget.maxLength,
          // Default counter sits flush under the field with barely any gap
          // (isDense tightens it further) - build it manually with breathing
          // room both above (separating it from the input row) and below
          // (separating it from the surrounding box's bottom edge, since the
          // DecoratedBox background wraps the counter too).
          buildCounter: widget.maxLength == null
              ? null
              : (
                  context, {
                  required currentLength,
                  required maxLength,
                  required isFocused,
                }) => Padding(
                  padding: const EdgeInsets.only(top: 6, bottom: 6),
                  child: Text(
                    '$currentLength/$maxLength',
                    style: AppTextStyles.bodyLarge.copyWith(
                      color: AppColors.onSurfaceVariant,
                      fontSize: 11,
                    ),
                  ),
                ),
          decoration: InputDecoration(
            isDense: true,
            border: InputBorder.none,
            contentPadding: const EdgeInsets.symmetric(
              horizontal: 14,
              vertical: 16,
            ),
            hintText: widget.hintText,
            hintStyle: AppTextStyles.bodyLarge.copyWith(
              color: AppColors.onSurfaceVariant,
            ),
            prefixIcon: widget.prefixIcon,
            suffixIcon: widget.suffixIcon,
          ),
        ),
      ),
    );
  }
}
