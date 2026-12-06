import 'dart:async';

import 'package:carnine_frontend/features/settings/presentation/licenses_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';

/// "System → Lizenzen" (#123): the licence texts as a list, a tap opens one.
/// Without the backend a notice with a retry stands above Flutter's own.
class LicensesPage extends StatelessWidget {
  const LicensesPage({required this.controller, super.key});

  final LicensesController controller;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: controller,
      builder: (context, _) {
        final open = controller.selected;
        if (open != null) {
          return _LicenseTextView(entry: open);
        }
        return _LicenseList(controller: controller);
      },
    );
  }
}

class _LicenseList extends StatelessWidget {
  const _LicenseList({required this.controller});

  final LicensesController controller;

  static const double _rowHeight = 80;
  static const double _gap = 10;

  @override
  Widget build(BuildContext context) {
    final entries = controller.entries;
    if (controller.isLoading && entries.isEmpty) {
      return const Center(
        child: CircularProgressIndicator(color: AppColors.primary),
      );
    }
    final failed = controller.systemFailed;
    return ListView.separated(
      itemCount: entries.length + (failed ? 1 : 0),
      separatorBuilder: (_, _) => const SizedBox(height: _gap),
      itemBuilder: (context, index) {
        if (failed && index == 0) {
          return _Unavailable(
            isLoading: controller.isLoading,
            onRetry: () => unawaited(controller.retry()),
          );
        }
        final entry = entries[index - (failed ? 1 : 0)];
        return SizedBox(
          height: _rowHeight,
          child: _LicenseRow(entry: entry, onTap: () => controller.open(entry)),
        );
      },
    );
  }
}

class _LicenseRow extends StatelessWidget {
  const _LicenseRow({required this.entry, required this.onTap});

  final LicensePageEntry entry;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final heading = entry.heading(l10n);

    return Semantics(
      button: true,
      label: heading,
      excludeSemantics: true,
      child: Material(
        color: AppColors.surfaceContainer,
        borderRadius: BorderRadius.circular(8),
        child: InkWell(
          onTap: onTap,
          borderRadius: BorderRadius.circular(8),
          splashColor: AppColors.primary20,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 20),
            child: Row(
              children: [
                const Icon(Icons.description, color: AppColors.primary),
                const SizedBox(width: 16),
                Expanded(
                  child: Text(
                    heading,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: AppTextStyles.headlineLarge.copyWith(
                      color: AppColors.onSurface,
                      fontSize: 18,
                    ),
                  ),
                ),
                const Icon(Icons.chevron_right, color: AppColors.primary),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// The backend did not answer: its texts are missing, a retry asks again.
class _Unavailable extends StatelessWidget {
  const _Unavailable({required this.isLoading, required this.onRetry});

  final bool isLoading;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return Container(
      key: const ValueKey('licenses-unavailable'),
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 12),
      decoration: BoxDecoration(
        color: AppColors.surfaceContainerHigh,
        borderRadius: BorderRadius.circular(8),
      ),
      child: Row(
        children: [
          const Icon(Icons.warning_amber_rounded, color: AppColors.error),
          const SizedBox(width: 16),
          Expanded(
            child: Text(
              l10n.text(AppTextKey.settingsLicensesUnavailable),
              style: AppTextStyles.bodyLarge.copyWith(
                color: AppColors.onSurfaceVariant,
              ),
            ),
          ),
          const SizedBox(width: 16),
          SizedBox(
            height: 56,
            child: TextButton(
              onPressed: isLoading ? null : onRetry,
              child: Text(l10n.text(AppTextKey.mediaRetry)),
            ),
          ),
        ],
      ),
    );
  }
}

/// One text, line by line, every line the same height: the list then knows
/// where each line is and jumps anywhere at once, also when the scrollbar is
/// dragged. Otherwise it would lay out every line on the way, tens of
/// thousands in the longest texts. The lines are broken to the width first.
class _LicenseTextView extends StatefulWidget {
  const _LicenseTextView({required this.entry});

  final LicensePageEntry entry;

  @override
  State<_LicenseTextView> createState() => _LicenseTextViewState();
}

class _LicenseTextViewState extends State<_LicenseTextView> {
  final ScrollController _scroll = ScrollController();

  static const double _fontSize = 13;
  static const double _lineHeight = 1.4;
  static const double _scrollbarRoom = 28;

  static final TextStyle _style = AppTextStyles.bodyLarge.copyWith(
    color: AppColors.onSurfaceVariant,
    fontSize: _fontSize,
    height: _lineHeight,
  );

  /// How many characters fit, reckoned with capitals, which are wider than
  /// most text; the rare line still too long fades out at the edge.
  static int _columns(double width) {
    final painter = TextPainter(
      text: TextSpan(text: 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', style: _style),
      textDirection: TextDirection.ltr,
    )..layout();
    final perChar = painter.width / 26;
    painter.dispose();
    return perChar <= 0 ? 80 : (width / perChar).floor();
  }

  @override
  void dispose() {
    _scroll.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          widget.entry.heading(l10n),
          style: AppTextStyles.headlineLarge.copyWith(
            color: AppColors.primary,
            fontSize: 20,
          ),
        ),
        const SizedBox(height: 12),
        Expanded(
          child: LayoutBuilder(
            builder: (context, constraints) => _lines(
              widget.entry.wrapped(
                _columns(constraints.maxWidth - _scrollbarRoom),
              ),
            ),
          ),
        ),
      ],
    );
  }

  Widget _lines(List<String> lines) {
    return Scrollbar(
      controller: _scroll,
      thumbVisibility: true,
      interactive: true,
      thickness: 12,
      radius: const Radius.circular(6),
      child: ListView.builder(
        key: const ValueKey('license-text'),
        controller: _scroll,
        padding: const EdgeInsets.only(right: _scrollbarRoom),
        itemExtent: _fontSize * _lineHeight,
        itemCount: lines.length,
        itemBuilder: (context, index) => Text(
          lines[index],
          maxLines: 1,
          softWrap: false,
          overflow: TextOverflow.fade,
          style: _style,
        ),
      ),
    );
  }
}
