function _Ppmd7_MakeEscFreq @ 100015304


undefined8 * _Ppmd7_MakeEscFreq(undefined8 *param_1,uint param_2,uint *param_3)

{
  long lVar1;
  long lVar2;
  ushort uVar3;
  ushort uVar4;
  undefined8 *puVar5;
  uint uVar6;
  ushort *puVar7;
  
  puVar7 = (ushort *)*param_1;
  uVar3 = *puVar7;
  if (uVar3 == 0x100) {
    puVar5 = param_1 + 0x7b;
    uVar6 = 1;
  }
  else {
    uVar6 = uVar3 - param_2;
    lVar1 = 8;
    if ((uint)uVar3 * 0xb <= (uint)puVar7[1]) {
      lVar1 = 0;
    }
    lVar2 = 0x10;
    if (param_2 <= uVar6) {
      lVar2 = 0;
    }
    lVar1 = (ulong)*(uint *)(param_1 + 5) * 4 +
            lVar1 + lVar2 +
            (ulong)(uVar6 < (uint)*(ushort *)(param_1[8] + (ulong)*(uint *)(puVar7 + 4)) -
                            (uint)uVar3) * 4 +
            (ulong)*(byte *)((long)param_1 + (ulong)uVar6 + 0x2c7) * 0x40;
    puVar5 = (undefined8 *)((long)param_1 + lVar1 + 0x3dc);
    uVar3 = *(ushort *)((long)param_1 + lVar1 + 0x3dc);
    uVar4 = uVar3 >> (ulong)(*(byte *)((long)param_1 + lVar1 + 0x3de) & 0x1f);
    uVar6 = (uint)uVar4;
    *(ushort *)((long)param_1 + lVar1 + 0x3dc) = uVar3 - uVar4;
    if (uVar6 < 2) {
      uVar6 = 1;
    }
  }
  *param_3 = uVar6;
  return puVar5;
}

