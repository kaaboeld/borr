function _Ppmd7_Construct @ 10001497c


/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void _Ppmd7_Construct(long param_1)

{
  uint uVar1;
  int iVar2;
  undefined8 uVar3;
  ulong uVar4;
  long lVar5;
  int iVar6;
  ulong uVar7;
  int iVar8;
  
  uVar4 = 0;
  uVar7 = 0;
  *(undefined8 *)(param_1 + 0x40) = 0;
  do {
    iVar8 = 4;
    if (uVar4 < 0xc) {
      iVar8 = ((uint)(uVar4 >> 2) & 0x3fffffff) + 1;
    }
    do {
      *(char *)(param_1 + 0xb0 + uVar7) = (char)uVar4;
      uVar1 = (int)uVar7 + 1;
      uVar7 = (ulong)uVar1;
      iVar8 = iVar8 + -1;
    } while (iVar8 != 0);
    *(char *)(param_1 + 0x88 + uVar4) = (char)uVar1;
    uVar4 = uVar4 + 1;
  } while (uVar4 != 0x26);
  lVar5 = 0;
  *(undefined2 *)(param_1 + 0x1c8) = 0x200;
  *(undefined8 *)(param_1 + 0x1ca) = 0x404040404040404;
  *(undefined1 *)(param_1 + 0x1d2) = 4;
  *(undefined8 *)(param_1 + 0x2c0) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x1db) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x1d3) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x1eb) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x1e3) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x1fb) = 0x606060606060606;
  *(undefined8 *)(param_1 + 499) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x20b) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x203) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x21b) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x213) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x22b) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x223) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x23b) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x233) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x24b) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x243) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x25b) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x253) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x26b) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x263) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x27b) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x273) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x28b) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x283) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x29b) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x293) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x2ab) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x2a3) = 0x606060606060606;
  *(undefined8 *)(param_1 + 699) = 0x606060606060606;
  *(undefined8 *)(param_1 + 0x2b3) = 0x606060606060606;
  *(undefined2 *)(param_1 + 0x2c8) = 0x100;
  iVar6 = 1;
  *(undefined1 *)(param_1 + 0x2ca) = 2;
  iVar8 = 3;
  do {
    *(char *)(param_1 + 0x2cb + lVar5) = (char)iVar8;
    uVar3 = __PPMD7_kExpEscape;
    iVar2 = iVar6 + -1;
    iVar6 = iVar8 + -1;
    if (iVar2 == 0) {
      iVar8 = iVar8 + 1;
    }
    else {
      iVar6 = iVar2;
    }
    lVar5 = lVar5 + 1;
  } while (lVar5 != 0xfd);
  *(undefined8 *)(param_1 + 0x3d0) = _UNK_100144968;
  *(undefined8 *)(param_1 + 0x3c8) = uVar3;
  return;
}

