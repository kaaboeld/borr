function GetGroup @ 1000a6934
requested GetGroup


/* NArchive::N7z::GetGroup(CRecordVector<NArchive::N7z::CFilterMode2>&, NArchive::N7z::CFilterMode2
   const&) */

void NArchive::N7z::GetGroup(CRecordVector *param_1,CFilterMode2 *param_2)

{
  undefined4 uVar1;
  uint uVar2;
  ulong uVar3;
  undefined8 *puVar4;
  int *piVar5;
  undefined8 uVar6;
  undefined8 uVar7;
  
  if (*(uint *)(param_1 + 8) != 0) {
    uVar3 = 0;
    piVar5 = (int *)(*(long *)param_1 + 8);
    do {
      if ((((*(int *)param_2 == piVar5[-2]) && (*(int *)(param_2 + 4) == piVar5[-1])) &&
          (*(int *)(param_2 + 8) == *piVar5)) && (param_2[0xc] == *(CFilterMode2 *)(piVar5 + 1))) {
        return;
      }
      uVar3 = uVar3 + 1;
      piVar5 = piVar5 + 5;
    } while (*(uint *)(param_1 + 8) != uVar3);
  }
  uVar7 = *(undefined8 *)(param_2 + 8);
  uVar6 = *(undefined8 *)param_2;
  uVar1 = *(undefined4 *)(param_2 + 0x10);
  CRecordVector<NArchive::N7z::CFilterMode2>::ReserveOnePosition
            ((CRecordVector<NArchive::N7z::CFilterMode2> *)param_1);
  uVar2 = *(uint *)(param_1 + 8);
  *(uint *)(param_1 + 8) = uVar2 + 1;
  puVar4 = (undefined8 *)(*(long *)param_1 + (ulong)uVar2 * 0x14);
  puVar4[1] = uVar7;
  *puVar4 = uVar6;
  *(undefined4 *)(puVar4 + 2) = uVar1;
  return;
}

