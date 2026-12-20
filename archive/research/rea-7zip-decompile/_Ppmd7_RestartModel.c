function _Ppmd7_RestartModel @ 100014b1c


void _Ppmd7_RestartModel(undefined8 *param_1)

{
  uint uVar1;
  short sVar2;
  int iVar3;
  long lVar4;
  undefined1 *puVar5;
  short *psVar6;
  long lVar7;
  uint uVar8;
  long lVar9;
  undefined2 *puVar10;
  short *psVar11;
  ulong uVar12;
  short *psVar13;
  
  iVar3 = 0;
  param_1[0x38] = 0;
  param_1[0x35] = 0;
  param_1[0x34] = 0;
  param_1[0x37] = 0;
  param_1[0x36] = 0;
  param_1[0x31] = 0;
  param_1[0x30] = 0;
  param_1[0x33] = 0;
  param_1[0x32] = 0;
  param_1[0x2d] = 0;
  param_1[0x2c] = 0;
  param_1[0x2f] = 0;
  param_1[0x2e] = 0;
  param_1[0x29] = 0;
  param_1[0x28] = 0;
  param_1[0x2b] = 0;
  param_1[0x2a] = 0;
  param_1[0x27] = 0;
  param_1[0x26] = 0;
  uVar1 = *(uint *)((long)param_1 + 0x34);
  lVar4 = param_1[8] + (ulong)*(uint *)((long)param_1 + 0x3c);
  lVar7 = lVar4 + (ulong)uVar1;
  uVar8 = *(uint *)((long)param_1 + 0x24);
  *(uint *)(param_1 + 3) = uVar8;
  if (0xb < uVar8) {
    uVar8 = 0xc;
  }
  puVar10 = (undefined2 *)(lVar7 + -0xc);
  *puVar10 = 0x100;
  puVar5 = (undefined1 *)(lVar7 - (ulong)((uVar1 / 0x60) * 0x54));
  *(uint *)((long)param_1 + 0x2c) = ~uVar8;
  *(uint *)(param_1 + 6) = ~uVar8;
  param_1[9] = puVar5 + 0x600;
  param_1[10] = puVar10;
  param_1[0xb] = lVar4;
  param_1[0xc] = puVar5;
  *(undefined4 *)(param_1 + 7) = 0;
  *(undefined4 *)(param_1 + 4) = 0;
  *param_1 = puVar10;
  param_1[1] = puVar10;
  param_1[2] = puVar5;
  *(undefined2 *)(lVar7 + -10) = 0x101;
  *(int *)(lVar7 + -8) = (int)puVar5 - *(int *)(param_1 + 8);
  *(undefined4 *)(lVar7 + -4) = 0;
  do {
    *puVar5 = (char)iVar3;
    puVar5[1] = 1;
    *(undefined4 *)(puVar5 + 2) = 0;
    iVar3 = iVar3 + 1;
    puVar5 = puVar5 + 6;
  } while (iVar3 != 0x100);
  lVar4 = 0;
  psVar6 = (short *)((long)param_1 + 0xa1c);
  do {
    lVar7 = 0;
    uVar8 = (int)lVar4 + 2;
    psVar11 = psVar6;
    do {
      sVar2 = 0;
      if (uVar8 != 0) {
        sVar2 = (short)((ushort)(&_PPMD7_kInitBinEsc)[lVar7] / uVar8);
      }
      uVar12 = 0xfffffffffffffff8;
      psVar13 = psVar11;
      do {
        *psVar13 = 0x4000 - sVar2;
        uVar12 = uVar12 + 8;
        psVar13 = psVar13 + 8;
      } while (uVar12 < 0x38);
      lVar7 = lVar7 + 1;
      psVar11 = psVar11 + 1;
    } while (lVar7 != 8);
    lVar4 = lVar4 + 1;
    psVar6 = psVar6 + 0x40;
  } while (lVar4 != 0x80);
  lVar7 = 0;
  lVar4 = (long)param_1 + 0x3dc;
  do {
    lVar9 = 0;
    do {
      *(short *)(lVar4 + lVar9) = (short)lVar7 * 0x28 + 0x50;
      ((short *)(lVar4 + lVar9))[1] = 0x403;
      lVar9 = lVar9 + 4;
    } while ((int)lVar9 != 0x40);
    lVar7 = lVar7 + 1;
    lVar4 = lVar4 + 0x40;
  } while (lVar7 != 0x19);
  *(undefined4 *)(param_1 + 0x7b) = 0x40070000;
  return;
}

