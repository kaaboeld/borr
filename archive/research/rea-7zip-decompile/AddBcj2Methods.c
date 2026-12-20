function AddBcj2Methods @ 1000a7504
requested AddBcj2Methods


/* NArchive::N7z::AddBcj2Methods(NArchive::N7z::CCompressionMethodMode&) */

undefined8 NArchive::N7z::AddBcj2Methods(CCompressionMethodMode *param_1)

{
  ulong uVar1;
  uint uVar2;
  uint uVar3;
  undefined8 uVar4;
  long *plVar5;
  undefined8 *puVar6;
  long lVar7;
  undefined8 local_58;
  undefined8 uStack_50;
  undefined8 local_48;
  undefined8 local_40;
  undefined4 local_38;
  undefined1 local_34;
  
  uStack_50 = 0;
  local_58 = 0;
  local_38 = 1;
  local_34 = 0;
  local_48 = 0x30101;
  local_40 = DAT_1001448e8;
  CProps::AddProp32((CProps *)&local_58,1,0x100000);
  CProps::AddProp32((CProps *)&local_58,8,0x80);
  CProps::AddProp32((CProps *)&local_58,0xd,1);
  CProps::AddProp32((CProps *)&local_58,7,2);
  CProps::AddProp32((CProps *)&local_58,6,0);
  uVar2 = *(uint *)(param_1 + 8);
  if ((*(int *)(param_1 + 0x18) == 0) && (2 < uVar2)) {
    lVar7 = 1;
    do {
      CRecordVector<NArchive::NSquashfs::CItem>::ReserveOnePosition
                ((CRecordVector<NArchive::NSquashfs::CItem> *)(param_1 + 0x10));
      uVar3 = *(uint *)(param_1 + 0x18);
      *(uint *)(param_1 + 0x18) = uVar3 + 1;
      plVar5 = (long *)(*(long *)(param_1 + 0x10) + (ulong)uVar3 * 0xc);
      *plVar5 = lVar7;
      uVar1 = lVar7 + 2;
      lVar7 = lVar7 + 1;
      *(int *)(plVar5 + 1) = (int)lVar7;
    } while (uVar1 < *(uint *)(param_1 + 8));
  }
  CRecordVector<unsigned_long_long>::ReserveOnePosition
            ((CRecordVector<unsigned_long_long> *)param_1);
  CObjectVector<NArchive::N7z::CMethodFull>::AddInReserved
            ((CObjectVector<NArchive::N7z::CMethodFull> *)param_1,(CMethodFull *)&local_58);
  CRecordVector<unsigned_long_long>::ReserveOnePosition
            ((CRecordVector<unsigned_long_long> *)param_1);
  CObjectVector<NArchive::N7z::CMethodFull>::AddInReserved
            ((CObjectVector<NArchive::N7z::CMethodFull> *)param_1,(CMethodFull *)&local_58);
  uVar4 = AddBondForFilter(param_1);
  if ((int)uVar4 == 0) {
    CRecordVector<NArchive::NSquashfs::CItem>::ReserveOnePosition
              ((CRecordVector<NArchive::NSquashfs::CItem> *)(param_1 + 0x10));
    uVar3 = *(uint *)(param_1 + 0x18);
    *(uint *)(param_1 + 0x18) = uVar3 + 1;
    puVar6 = (undefined8 *)(*(long *)(param_1 + 0x10) + (ulong)uVar3 * 0xc);
    *puVar6 = 0x100000000;
    *(uint *)(puVar6 + 1) = uVar2;
    CRecordVector<NArchive::NSquashfs::CItem>::ReserveOnePosition
              ((CRecordVector<NArchive::NSquashfs::CItem> *)(param_1 + 0x10));
    uVar3 = *(uint *)(param_1 + 0x18);
    *(uint *)(param_1 + 0x18) = uVar3 + 1;
    puVar6 = (undefined8 *)(*(long *)(param_1 + 0x10) + (ulong)uVar3 * 0xc);
    *puVar6 = 0x200000000;
    *(uint *)(puVar6 + 1) = uVar2 + 1;
  }
  CObjectVector<CProp>::~CObjectVector((CObjectVector<CProp> *)&local_58);
  return uVar4;
}

