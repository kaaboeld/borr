function _Bcj2Enc_Encode @ 100004830


void _Bcj2Enc_Encode(long param_1)

{
  uint uVar1;
  undefined4 uVar2;
  ulong uVar3;
  undefined1 *puVar4;
  uint uVar5;
  undefined1 *puVar6;
  int iVar7;
  undefined1 *puVar8;
  uint uVar9;
  undefined1 *puVar10;
  
  uVar1 = *(uint *)(param_1 + 0x90);
  if (uVar1 != 0) {
    uVar9 = 0;
    puVar4 = (undefined1 *)(param_1 + 0x94);
    puVar6 = *(undefined1 **)(param_1 + 0x48);
    uVar2 = *(undefined4 *)(param_1 + 0x54);
    puVar10 = *(undefined1 **)(param_1 + 0x40);
    while( true ) {
      if (puVar10 != puVar6) {
        *(undefined4 *)(param_1 + 0x54) = 0;
      }
      *(undefined1 **)(param_1 + 0x40) = puVar4;
      *(undefined1 **)(param_1 + 0x48) = puVar4 + uVar1;
      _Bcj2Enc_Encode_2(param_1);
      uVar5 = (int)*(undefined8 *)(param_1 + 0x40) - (int)puVar4;
      uVar1 = *(int *)(param_1 + 0x90) - uVar5;
      uVar3 = (ulong)uVar1;
      *(uint *)(param_1 + 0x90) = uVar1;
      if (uVar1 != 0) {
        puVar8 = puVar4;
        do {
          *puVar8 = puVar8[uVar5];
          uVar3 = uVar3 - 1;
          puVar8 = puVar8 + 1;
        } while (uVar3 != 0);
      }
      *(undefined1 **)(param_1 + 0x40) = puVar10;
      *(undefined1 **)(param_1 + 0x48) = puVar6;
      *(undefined4 *)(param_1 + 0x54) = uVar2;
      if (*(int *)(param_1 + 0x50) != 4) {
        if (uVar1 <= uVar9) {
          uVar9 = uVar1;
        }
        *(ulong *)(param_1 + 0x40) = (long)puVar10 - (ulong)uVar9;
        *(uint *)(param_1 + 0x90) = uVar1 - uVar9;
        return;
      }
      if (puVar10 == puVar6) {
        return;
      }
      if (uVar1 <= uVar9) break;
      puVar4[uVar1] = *puVar10;
      uVar1 = uVar1 + 1;
      *(uint *)(param_1 + 0x90) = uVar1;
      *(undefined1 **)(param_1 + 0x40) = puVar10 + 1;
      uVar9 = uVar9 + 1;
      puVar10 = puVar10 + 1;
    }
    *(ulong *)(param_1 + 0x40) = (long)puVar10 - (ulong)uVar1;
    *(undefined4 *)(param_1 + 0x90) = 0;
  }
  _Bcj2Enc_Encode_2(param_1);
  if (*(int *)(param_1 + 0x50) == 4) {
    puVar4 = *(undefined1 **)(param_1 + 0x40);
    uVar3 = *(long *)(param_1 + 0x48) - (long)puVar4;
    iVar7 = (int)uVar3;
    if (iVar7 != 0) {
      *(long *)(param_1 + 0x40) = *(long *)(param_1 + 0x48);
      *(int *)(param_1 + 0x90) = iVar7;
      uVar3 = uVar3 & 0xffffffff;
      puVar6 = (undefined1 *)(param_1 + 0x94);
      do {
        *puVar6 = *puVar4;
        uVar3 = uVar3 - 1;
        puVar4 = puVar4 + 1;
        puVar6 = puVar6 + 1;
      } while (uVar3 != 0);
    }
  }
  return;
}

