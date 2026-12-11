import 'dart:async';

import 'package:carnine_frontend/features/bluetooth/data/bluetooth_backend.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/bluetooth_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';

/// "Handy koppeln" (#284): opens the window, then shows the countdown, the
/// code to compare very large, and how it ended.
class PairingDialog extends StatelessWidget {
  const PairingDialog({required this.controller, super.key});

  final BluetoothController controller;

  /// Opens the window and the dialog; it closes with "Abbrechen" or after
  /// the end.
  static Future<void> show(
    BuildContext context, {
    required BluetoothController controller,
  }) async {
    unawaited(controller.startPairing());
    await showDialog<void>(
      context: context,
      barrierDismissible: false,
      builder: (_) => PairingDialog(controller: controller),
    );
  }

  /// "530 525": two groups of three, easier to compare.
  static String groupedPasskey(String passkey) => passkey.length == 6
      ? '${passkey.substring(0, 3)} ${passkey.substring(3)}'
      : passkey;

  /// "1:42".
  static String clock(int seconds) {
    final s = seconds < 0 ? 0 : seconds;
    return '${s ~/ 60}:${(s % 60).toString().padLeft(2, '0')}';
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return ListenableBuilder(
      listenable: controller,
      builder: (context, _) {
        final phase = controller.phase;

        void cancel() {
          unawaited(controller.cancelPairing());
          Navigator.of(context).pop();
        }

        void finish() {
          controller.closePairing();
          Navigator.of(context).pop();
        }

        final cancelButton = TextButton(
          key: const ValueKey('pairing-cancel'),
          onPressed: cancel,
          child: Text(l10n.text(AppTextKey.settingsExitPasswordCancelAction)),
        );
        final doneButton = TextButton(
          key: const ValueKey('pairing-done'),
          onPressed: finish,
          child: Text(l10n.text(AppTextKey.bluetoothDone)),
        );

        return AlertDialog(
          title: Text(l10n.text(AppTextKey.bluetoothPairButton)),
          content: SizedBox(width: 520, child: _content(context, l10n, phase)),
          actions: switch (phase) {
            PairingPhase.confirm => [
              cancelButton,
              FilledButton(
                key: const ValueKey('pairing-confirm'),
                onPressed: () => unawaited(controller.confirmCode()),
                child: Text(l10n.text(AppTextKey.bluetoothPairingConfirm)),
              ),
            ],
            PairingPhase.failed => [
              doneButton,
              FilledButton(
                key: const ValueKey('pairing-retry'),
                onPressed: () => unawaited(controller.startPairing()),
                child: Text(l10n.text(AppTextKey.bluetoothPairingRetry)),
              ),
            ],
            PairingPhase.paired ||
            PairingPhase.limit ||
            PairingPhase.idle => [doneButton],
            PairingPhase.opening ||
            PairingPhase.waiting ||
            PairingPhase.confirming => [cancelButton],
          },
        );
      },
    );
  }

  Widget _content(
    BuildContext context,
    AppLocalizations l10n,
    PairingPhase phase,
  ) {
    final body = AppTextStyles.bodyLarge.copyWith(color: AppColors.onSurface);
    final quiet = AppTextStyles.bodyLarge.copyWith(
      color: AppColors.onSurfaceVariant,
    );
    final countdown = Text(
      l10n.bluetoothTimeLeft(clock(controller.secondsLeft)),
      key: const ValueKey('pairing-countdown'),
      style: quiet,
    );

    return switch (phase) {
      PairingPhase.opening || PairingPhase.idle => _Line(
        icon: const SizedBox.square(
          dimension: 28,
          child: CircularProgressIndicator(color: AppColors.primary),
        ),
        text: Text(l10n.text(AppTextKey.bluetoothPairingOpening), style: body),
      ),
      PairingPhase.waiting => Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          _Line(
            icon: const Icon(
              Icons.bluetooth_searching,
              color: AppColors.primary,
              size: 40,
            ),
            text: Text(
              l10n.text(AppTextKey.bluetoothPairingWaiting),
              style: body,
            ),
          ),
          const SizedBox(height: 16),
          countdown,
        ],
      ),
      PairingPhase.confirm => Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (controller.pairingDevice.isNotEmpty)
            Text(controller.pairingDevice, style: quiet),
          const SizedBox(height: 8),
          Text(
            groupedPasskey(controller.passkey),
            key: const ValueKey('pairing-passkey'),
            style: AppTextStyles.headlineLarge.copyWith(
              color: AppColors.primary,
              fontSize: 64,
              letterSpacing: 6,
            ),
          ),
          const SizedBox(height: 12),
          Text(l10n.text(AppTextKey.bluetoothPairingCompare), style: body),
          const SizedBox(height: 12),
          countdown,
        ],
      ),
      PairingPhase.confirming => _Line(
        icon: const SizedBox.square(
          dimension: 28,
          child: CircularProgressIndicator(color: AppColors.primary),
        ),
        text: Text(
          l10n.text(AppTextKey.bluetoothPairingConfirming),
          style: body,
        ),
      ),
      PairingPhase.paired => _Line(
        icon: const Icon(
          Icons.check_circle,
          color: AppColors.primary,
          size: 40,
        ),
        text: Text(
          l10n.bluetoothPaired(controller.pairingDevice),
          key: const ValueKey('pairing-paired'),
          style: body,
        ),
      ),
      PairingPhase.failed => _Line(
        icon: const Icon(Icons.error_outline, color: AppColors.error, size: 40),
        text: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(
              l10n.text(AppTextKey.bluetoothPairingFailed),
              key: const ValueKey('pairing-failed'),
              style: body,
            ),
            if (_reason(controller.failure) case final reason?) ...[
              const SizedBox(height: 4),
              Text(l10n.text(reason), style: quiet),
            ],
            // The window ran out without a code: often a phone that still
            // keeps an old pairing and tries its old key (#324).
            if (controller.failure == PairingFailure.timeout) ...[
              const SizedBox(height: 12),
              Text(
                l10n.text(AppTextKey.bluetoothFailureTimeoutHint),
                key: const ValueKey('pairing-hint-unpair'),
                style: body,
              ),
            ],
          ],
        ),
      ),
      PairingPhase.limit => _Line(
        icon: const Icon(
          Icons.info_outline,
          color: AppColors.primary,
          size: 40,
        ),
        text: Text(
          l10n.bluetoothLimit(controller.devices?.maxDevices ?? 5),
          key: const ValueKey('pairing-limit'),
          style: body,
        ),
      ),
    };
  }

  static AppTextKey? _reason(PairingFailure failure) => switch (failure) {
    PairingFailure.timeout => AppTextKey.bluetoothFailureTimeout,
    PairingFailure.rejected => AppTextKey.bluetoothFailureRejected,
    PairingFailure.cancelled => AppTextKey.bluetoothFailureCancelled,
    PairingFailure.unknown => null,
  };
}

class _Line extends StatelessWidget {
  const _Line({required this.icon, required this.text});

  final Widget icon;
  final Widget text;

  @override
  Widget build(BuildContext context) {
    return Row(
      children: [
        icon,
        const SizedBox(width: 16),
        Expanded(child: text),
      ],
    );
  }
}
