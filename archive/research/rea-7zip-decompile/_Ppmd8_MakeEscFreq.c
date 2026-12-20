function _Ppmd8_MakeEscFreq @ 100017eb8


long _Ppmd8_MakeEscFreq(undefined8 *param_1,int param_2,uint *param_3)

{
  byte bVar1;
  ushort uVar2;
  ushort uVar3;
  long lVar4;
  long lVar5;
  uint uVar6;
  byte *pbVar7;
  
  pbVar7 = (byte *)*param_1;
  bVar1 = *pbVar7;
  if (bVar1 == 0xff) {
    lVar5 = (long)param_1 + 0x46c;
    uVar6 = 1;
  }
  else {
    lVar5 = 8;
    if (param_2 + (uint)*(byte *)(param_1[8] + (ulong)*(uint *)(pbVar7 + 8)) <= (uint)bVar1 * 2) {
      lVar5 = 0;
    }
    lVar4 = (ulong)pbVar7[1] * 4 +
            lVar5 + (ulong)((uint)bVar1 * 0xb + 0xb < (uint)*(ushort *)(pbVar7 + 2)) * 4 +
                    (ulong)*(byte *)((long)param_1 + (ulong)(uint)bVar1 + 0x35a) * 0x80;
    lVar5 = (long)param_1 + lVar4 + 0x2f0;
    uVar2 = *(ushort *)((long)param_1 + lVar4 + 0x2f0);
    uVar3 = uVar2 >> (ulong)(*(byte *)((long)param_1 + lVar4 + 0x2f2) & 0x1f);
    uVar6 = (uint)uVar3;
    *(ushort *)((long)param_1 + lVar4 + 0x2f0) = uVar2 - uVar3;
    if (uVar6 < 2) {
      uVar6 = 1;
    }
  }
  *param_3 = uVar6;
  return lVar5;
}

