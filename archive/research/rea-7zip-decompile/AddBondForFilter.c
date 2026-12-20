function AddBondForFilter @ 1000a76c8
requested AddBondForFilter


/* NArchive::N7z::AddBondForFilter(NArchive::N7z::CCompressionMethodMode&) */

undefined8 NArchive::N7z::AddBondForFilter(CCompressionMethodMode *param_1)

{
  uint uVar1;
  undefined8 *puVar2;
  uint *puVar3;
  ulong uVar4;
  uint uVar5;
  
  if (1 < *(uint *)(param_1 + 8)) {
    uVar5 = 1;
    do {
      puVar3 = (uint *)(*(long *)(param_1 + 0x10) + 8);
      uVar4 = (ulong)*(uint *)(param_1 + 0x18);
      if (*(uint *)(param_1 + 0x18) == 0) {
        uVar5 = 1;
LAB_1000a7738:
        CRecordVector<NArchive::NSquashfs::CItem>::ReserveOnePosition
                  ((CRecordVector<NArchive::NSquashfs::CItem> *)(param_1 + 0x10));
        uVar1 = *(uint *)(param_1 + 0x18);
        *(uint *)(param_1 + 0x18) = uVar1 + 1;
        puVar2 = (undefined8 *)(*(long *)(param_1 + 0x10) + (ulong)uVar1 * 0xc);
        *puVar2 = 0;
        *(uint *)(puVar2 + 1) = uVar5;
        return 0;
      }
      while (*puVar3 != uVar5) {
        uVar4 = uVar4 - 1;
        puVar3 = puVar3 + 3;
        if (uVar4 == 0) goto LAB_1000a7738;
      }
      uVar5 = uVar5 + 1;
    } while (uVar5 != *(uint *)(param_1 + 8));
  }
  return 0x80070057;
}

