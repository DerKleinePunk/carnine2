import 'dart:async';

import 'package:carnine_frontend/features/bluetooth/data/bluetooth_backend.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/bluetooth_controller.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/widgets/pairing_dialog.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/map_tab.dart'
    show SettingsSwitchBlock;
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/styles/colors.dart';
import 'package:carnine_frontend/styles/text_styles.dart';
import 'package:flutter/material.dart';

/// "Geräte → Bluetooth" (#284): the switch, "Handy koppeln" and the paired
/// phones with "Entfernen". Grey with a note while there is no adapter.
class BluetoothPage extends StatefulWidget {
  const BluetoothPage({required this.controller, super.key});

  final BluetoothController controller;

  @override
  State<BluetoothPage> createState() => _BluetoothPageState();
}

class _BluetoothPageState extends State<BluetoothPage> {
  @override
  void initState() {
    super.initState();
    unawaited(widget.controller.loadDevices());
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final controller = widget.controller;

    return ListenableBuilder(
      listenable: controller,
      builder: (context, _) {
        final status = controller.status;
        final devices = controller.devices;
        final errorKey = controller.errorKey;
        final usable = status.available && status.enabled;

        return ListView(
          children: [
            SettingsSwitchBlock(
              key: const ValueKey('bluetooth-switch'),
              icon: Icons.bluetooth,
              title: l10n.text(AppTextKey.bluetoothSwitchTitle),
              description: l10n.text(AppTextKey.bluetoothSwitchDescription),
              isOn: status.enabled,
              isAvailable: status.available && !controller.busy,
              status: status.available
                  ? null
                  : l10n.text(AppTextKey.bluetoothUnavailable),
              error: errorKey == null ? null : l10n.text(errorKey),
              onTap: () => unawaited(controller.setEnabled(!status.enabled)),
            ),
            const SizedBox(height: 12),
            _PairButton(
              enabled: usable && !(devices?.full ?? false),
              note: !status.available
                  ? null
                  : (!status.enabled
                        ? l10n.text(AppTextKey.bluetoothOffHint)
                        : (devices?.full ?? false)
                        ? l10n.bluetoothLimit(devices?.maxDevices ?? 5)
                        : null),
              onTap: () => unawaited(
                PairingDialog.show(context, controller: controller),
              ),
            ),
            const SizedBox(height: 20),
            Text(
              devices == null
                  ? l10n.text(AppTextKey.bluetoothPairedTitle)
                  : '${l10n.text(AppTextKey.bluetoothPairedTitle)} '
                        '(${devices.devices.length}/${devices.maxDevices})',
              style: AppTextStyles.kineticSubtitle.copyWith(
                color: AppColors.onSurfaceVariant,
                fontSize: 13,
              ),
            ),
            const SizedBox(height: 10),
            if (devices != null && devices.devices.isEmpty)
              Text(
                l10n.text(AppTextKey.bluetoothNoDevices),
                key: const ValueKey('bluetooth-no-devices'),
                style: AppTextStyles.bodyLarge.copyWith(
                  color: AppColors.onSurfaceVariant,
                ),
              ),
            for (final device in devices?.devices ?? const <PairedDevice>[])
              Padding(
                padding: const EdgeInsets.only(bottom: 10),
                child: _DeviceRow(
                  device: device,
                  enabled: !controller.busy,
                  onRemove: () => unawaited(_confirmRemove(context, device)),
                ),
              ),
          ],
        );
      },
    );
  }

  Future<void> _confirmRemove(BuildContext context, PairedDevice device) async {
    final l10n = AppLocalizations.of(context);
    final remove = await showDialog<bool>(
      context: context,
      builder: (dialogContext) => AlertDialog(
        title: Text(l10n.bluetoothRemoveTitle(device.name)),
        content: Text(l10n.text(AppTextKey.bluetoothRemoveBody)),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(dialogContext).pop(false),
            child: Text(l10n.text(AppTextKey.settingsExitPasswordCancelAction)),
          ),
          TextButton(
            key: const ValueKey('bluetooth-remove-confirm'),
            onPressed: () => Navigator.of(dialogContext).pop(true),
            child: Text(l10n.text(AppTextKey.bluetoothRemove)),
          ),
        ],
      ),
    );
    if (remove ?? false) {
      await widget.controller.removeDevice(device);
    }
  }
}

/// "Handy koppeln", with why it is grey under it.
class _PairButton extends StatelessWidget {
  const _PairButton({
    required this.enabled,
    required this.note,
    required this.onTap,
  });

  final bool enabled;
  final String? note;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final text = note;
    final color = enabled ? AppColors.primary : AppColors.outline;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        SizedBox(
          height: 64,
          width: double.infinity,
          child: Semantics(
            button: true,
            enabled: enabled,
            label: l10n.text(AppTextKey.bluetoothPairButton),
            excludeSemantics: true,
            child: Material(
              color: AppColors.surfaceContainer,
              borderRadius: BorderRadius.circular(8),
              child: InkWell(
                key: const ValueKey('bluetooth-pair'),
                onTap: enabled ? onTap : null,
                borderRadius: BorderRadius.circular(8),
                splashColor: AppColors.primary20,
                child: DecoratedBox(
                  decoration: BoxDecoration(
                    borderRadius: BorderRadius.circular(8),
                    border: Border.all(
                      color: enabled
                          ? AppColors.primary
                          : AppColors.outlineVariant20,
                    ),
                  ),
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.center,
                    children: [
                      Icon(Icons.bluetooth_searching, color: color, size: 28),
                      const SizedBox(width: 12),
                      Text(
                        l10n.text(AppTextKey.bluetoothPairButton),
                        style: AppTextStyles.headlineLarge.copyWith(
                          color: color,
                          fontSize: 18,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
        if (text != null) ...[
          const SizedBox(height: 6),
          Text(
            text,
            key: const ValueKey('bluetooth-pair-note'),
            style: AppTextStyles.bodyLarge.copyWith(
              color: AppColors.onSurfaceVariant,
              fontSize: 12,
            ),
          ),
        ],
      ],
    );
  }
}

/// One paired phone: its name, "Verbunden" while it is, and "Entfernen".
class _DeviceRow extends StatelessWidget {
  const _DeviceRow({
    required this.device,
    required this.enabled,
    required this.onRemove,
  });

  final PairedDevice device;
  final bool enabled;
  final VoidCallback onRemove;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);

    return Container(
      key: ValueKey('bluetooth-device-${device.address}'),
      height: 64,
      padding: const EdgeInsets.only(left: 20, right: 8),
      decoration: BoxDecoration(
        color: AppColors.surfaceContainer,
        borderRadius: BorderRadius.circular(8),
        border: Border.all(
          color: device.connected
              ? AppColors.primary
              : AppColors.outlineVariant20,
        ),
      ),
      child: Row(
        children: [
          Icon(
            Icons.smartphone,
            color: device.connected
                ? AppColors.primary
                : AppColors.onSurfaceVariant,
          ),
          const SizedBox(width: 14),
          Expanded(
            child: Text(
              device.name.isEmpty ? device.address : device.name,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: AppTextStyles.headlineLarge.copyWith(
                color: AppColors.onSurface,
                fontSize: 17,
              ),
            ),
          ),
          if (device.connected) ...[
            const Icon(
              Icons.bluetooth_connected,
              color: AppColors.primary,
              size: 18,
            ),
            const SizedBox(width: 6),
            Text(
              l10n.text(AppTextKey.bluetoothConnected),
              style: AppTextStyles.bodyLarge.copyWith(
                color: AppColors.primary,
                fontSize: 13,
              ),
            ),
            const SizedBox(width: 16),
          ],
          SizedBox(
            height: 48,
            child: TextButton.icon(
              onPressed: enabled ? onRemove : null,
              icon: const Icon(Icons.delete_outline),
              label: Text(l10n.text(AppTextKey.bluetoothRemove)),
            ),
          ),
        ],
      ),
    );
  }
}
