function _LzmaEnc_Init @ 10000eb40


void _LzmaEnc_Init(long param_1)

{
  uint uVar1;
  uint uVar2;
  uint uVar3;
  long lVar4;
  ulong uVar5;
  undefined8 *puVar6;
  undefined8 *puVar7;
  long lVar8;
  void *pvVar9;
  
  *(undefined4 *)(param_1 + 0x44) = 0;
  *(undefined8 *)(param_1 + 0x58) = 0x100000001;
  *(undefined8 *)(param_1 + 0x50) = 0x100000001;
  *(undefined4 *)(param_1 + 0x70) = 0xffffffff;
  *(undefined8 *)(param_1 + 0x7c) = 0;
  *(undefined8 *)(param_1 + 0x74) = 0;
  *(undefined4 *)(param_1 + 0x84) = 0;
  *(undefined8 *)(param_1 + 0x88) = *(undefined8 *)(param_1 + 0x98);
  *(undefined8 *)(param_1 + 0xa8) = 0;
  *(undefined4 *)(param_1 + 0xb0) = 0;
  _memset_pattern16((void *)(param_1 + 0x2300),&DAT_100144840,0x20);
  lVar4 = 0;
  puVar6 = (undefined8 *)(param_1 + 0x2380);
  do {
    lVar8 = 0x10;
    puVar7 = puVar6;
    do {
      puVar7[1] = 0x400040004000400;
      *puVar7 = 0x400040004000400;
      puVar7[0x31] = 0x400040004000400;
      puVar7[0x30] = 0x400040004000400;
      puVar7 = puVar7 + 2;
      lVar8 = lVar8 + -8;
    } while (lVar8 != 0);
    *(undefined2 *)(param_1 + 0x2320 + lVar4 * 2) = 0x400;
    *(undefined2 *)(param_1 + 0x2338 + lVar4 * 2) = 0x400;
    *(undefined2 *)(param_1 + 0x2350 + lVar4 * 2) = 0x400;
    *(undefined2 *)(param_1 + 0x2368 + lVar4 * 2) = 0x400;
    lVar4 = lVar4 + 1;
    puVar6 = puVar6 + 4;
  } while (lVar4 != 0xc);
  pvVar9 = (void *)(param_1 + 0x2680);
  lVar4 = 4;
  do {
    _memset_pattern16(pvVar9,&DAT_100144840,0x80);
    pvVar9 = (void *)((long)pvVar9 + 0x80);
    lVar4 = lVar4 + -1;
  } while (lVar4 != 0);
  _memset_pattern16((void *)(param_1 + 0x2880),&DAT_100144840,0x100);
  uVar2 = *(uint *)(param_1 + 0xbc);
  uVar3 = *(uint *)(param_1 + 0xc0);
  uVar1 = uVar2 + uVar3;
  if (uVar1 < 0x38) {
    uVar5 = 0x300L << ((ulong)uVar1 & 0x3f);
    if (uVar5 < 2) {
      uVar5 = 1;
    }
    _memset_pattern16(*(void **)(param_1 + 0x68),&DAT_100144840,uVar5 << 1);
  }
  _memset_pattern16((void *)(param_1 + 0x2980),&DAT_100144840,0x200);
  _memset_pattern16((void *)(param_1 + 0x2b80),&DAT_100144840,0x200);
  _memset_pattern16((void *)(param_1 + 0x2d80),&DAT_100144840,0x200);
  _memset_pattern16((void *)(param_1 + 0x2f80),&DAT_100144840,0x200);
  lVar4 = 0;
  *(undefined8 *)(param_1 + 0x30) = 0;
  do {
    *(undefined4 *)(param_1 + 0xb988 + lVar4) = 0x40000000;
    lVar4 = lVar4 + 0x20;
  } while (lVar4 != 0x10000);
  *(undefined4 *)(param_1 + 0x4c) = 0;
  *(uint *)(param_1 + 0x60) = (0x100 << (ulong)(uVar3 & 0x1f)) - (0x100U >> (ulong)(uVar2 & 0x1f));
  *(int *)(param_1 + 100) = ~(-1 << (ulong)(*(uint *)(param_1 + 0xc4) & 0x1f));
  return;
}

