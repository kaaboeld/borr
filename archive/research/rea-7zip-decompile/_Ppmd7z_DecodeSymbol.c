function _Ppmd7z_DecodeSymbol @ 100015b04


ulong _Ppmd7z_DecodeSymbol(ulong *param_1)

{
  byte bVar1;
  ushort uVar2;
  ushort uVar3;
  short sVar4;
  char cVar5;
  uint uVar6;
  int iVar7;
  uint uVar8;
  uint uVar9;
  uint uVar10;
  short *psVar11;
  uint uVar12;
  ulong uVar13;
  long lVar14;
  int iVar15;
  byte *pbVar16;
  int iVar17;
  ulong uVar18;
  ushort *puVar19;
  byte *pbVar20;
  ushort *puVar21;
  uint local_154;
  byte local_150 [264];
  long local_48;
  
  local_48 = *(long *)PTR____stack_chk_guard_100180c30;
  puVar19 = (ushort *)*param_1;
  if (*puVar19 == 1) {
    puVar21 = puVar19 + 1;
    iVar15 = *(int *)((long)param_1 + 0x2c);
    uVar13 = param_1[8];
    uVar10 = *(byte *)param_1[2] + 0xc0 >> 5 & 8;
    lVar14 = (ulong)((int)param_1[4] + (iVar15 >> 0x1f) * -0x20 +
                     ((byte)*puVar21 + 0xc0 >> 4 & 0x10) + uVar10 +
                    (uint)*(byte *)((long)param_1 +
                                   (ulong)*(ushort *)(uVar13 + *(uint *)(puVar19 + 4)) + 0x1c7)) * 2
             + (ulong)*(byte *)((long)puVar19 + 3) * 0x80;
    *(uint *)(param_1 + 5) = uVar10;
    uVar2 = *(ushort *)((long)param_1 + lVar14 + 0x99c);
    uVar18 = param_1[0xd];
    uVar10 = *(uint *)((long)param_1 + 0x6c);
    uVar9 = ((uint)uVar18 >> 0xe) * (uint)uVar2;
    uVar6 = (uint)uVar2 - (uVar2 + 0x20 >> 7);
    sVar4 = (short)uVar6;
    if (uVar10 < uVar9) {
      *(short *)((long)param_1 + lVar14 + 0x99c) = sVar4 + 0x80;
      *(uint *)(param_1 + 0xd) = uVar9;
      if (uVar9 >> 0x18 == 0) {
        uVar9 = (**(code **)param_1[0xf])();
        *(int *)(param_1 + 0xd) = (int)param_1[0xd] << 8;
        *(uint *)((long)param_1 + 0x6c) = uVar9 | uVar10 << 8;
        uVar13 = param_1[8];
        iVar15 = *(int *)((long)param_1 + 0x2c);
      }
      bVar1 = *(byte *)((long)puVar19 + 3);
      uVar2 = puVar19[2];
      uVar3 = puVar19[3];
      uVar18 = (ulong)(byte)puVar19[1];
      param_1[2] = (ulong)puVar21;
      *(undefined4 *)(param_1 + 4) = 1;
      *(int *)((long)param_1 + 0x2c) = iVar15 + 1;
      *(byte *)((long)puVar19 + 3) = bVar1 + (char)(((bVar1 ^ 0xffffffff) & 0x80) >> 7);
      if (((int)param_1[3] == 0) &&
         (uVar13 = uVar13 + (ulong)uVar3 * 0x10000 + (ulong)uVar2, param_1[0xb] < uVar13)) {
        *param_1 = uVar13;
        param_1[1] = uVar13;
      }
      else {
        _Ppmd7_UpdateModel(param_1);
      }
      goto LAB_100015ff0;
    }
    *(short *)((long)param_1 + lVar14 + 0x99c) = sVar4;
    bVar1 = *(byte *)((long)param_1 + (ulong)(uVar6 >> 10) + 0x3c8);
    uVar12 = (uint)uVar18 - uVar9;
    *(uint *)(param_1 + 0xd) = uVar12;
    *(uint *)((long)param_1 + 0x6c) = uVar10 - uVar9;
    local_150[8] = 0xff;
    local_150[9] = 0xff;
    local_150[10] = 0xff;
    local_150[0xb] = 0xff;
    local_150[0xc] = 0xff;
    local_150[0xd] = 0xff;
    local_150[0xe] = 0xff;
    local_150[0xf] = 0xff;
    local_150[0] = 0xff;
    local_150[1] = 0xff;
    local_150[2] = 0xff;
    local_150[3] = 0xff;
    local_150[4] = 0xff;
    local_150[5] = 0xff;
    local_150[6] = 0xff;
    local_150[7] = 0xff;
    local_150[0x18] = 0xff;
    local_150[0x19] = 0xff;
    local_150[0x1a] = 0xff;
    local_150[0x1b] = 0xff;
    local_150[0x1c] = 0xff;
    local_150[0x1d] = 0xff;
    local_150[0x1e] = 0xff;
    local_150[0x1f] = 0xff;
    local_150[0x10] = 0xff;
    local_150[0x11] = 0xff;
    local_150[0x12] = 0xff;
    local_150[0x13] = 0xff;
    local_150[0x14] = 0xff;
    local_150[0x15] = 0xff;
    local_150[0x16] = 0xff;
    local_150[0x17] = 0xff;
    local_150[0x28] = 0xff;
    local_150[0x29] = 0xff;
    local_150[0x2a] = 0xff;
    local_150[0x2b] = 0xff;
    local_150[0x2c] = 0xff;
    local_150[0x2d] = 0xff;
    local_150[0x2e] = 0xff;
    local_150[0x2f] = 0xff;
    local_150[0x20] = 0xff;
    local_150[0x21] = 0xff;
    local_150[0x22] = 0xff;
    local_150[0x23] = 0xff;
    local_150[0x24] = 0xff;
    local_150[0x25] = 0xff;
    local_150[0x26] = 0xff;
    local_150[0x27] = 0xff;
    local_150[0x38] = 0xff;
    local_150[0x39] = 0xff;
    local_150[0x3a] = 0xff;
    local_150[0x3b] = 0xff;
    local_150[0x3c] = 0xff;
    local_150[0x3d] = 0xff;
    local_150[0x3e] = 0xff;
    local_150[0x3f] = 0xff;
    local_150[0x30] = 0xff;
    local_150[0x31] = 0xff;
    local_150[0x32] = 0xff;
    local_150[0x33] = 0xff;
    local_150[0x34] = 0xff;
    local_150[0x35] = 0xff;
    local_150[0x36] = 0xff;
    local_150[0x37] = 0xff;
    local_150[0x48] = 0xff;
    local_150[0x49] = 0xff;
    local_150[0x4a] = 0xff;
    local_150[0x4b] = 0xff;
    local_150[0x4c] = 0xff;
    local_150[0x4d] = 0xff;
    local_150[0x4e] = 0xff;
    local_150[0x4f] = 0xff;
    local_150[0x40] = 0xff;
    local_150[0x41] = 0xff;
    local_150[0x42] = 0xff;
    local_150[0x43] = 0xff;
    local_150[0x44] = 0xff;
    local_150[0x45] = 0xff;
    local_150[0x46] = 0xff;
    local_150[0x47] = 0xff;
    local_150[0x58] = 0xff;
    local_150[0x59] = 0xff;
    local_150[0x5a] = 0xff;
    local_150[0x5b] = 0xff;
    local_150[0x5c] = 0xff;
    local_150[0x5d] = 0xff;
    local_150[0x5e] = 0xff;
    local_150[0x5f] = 0xff;
    local_150[0x50] = 0xff;
    local_150[0x51] = 0xff;
    local_150[0x52] = 0xff;
    local_150[0x53] = 0xff;
    local_150[0x54] = 0xff;
    local_150[0x55] = 0xff;
    local_150[0x56] = 0xff;
    local_150[0x57] = 0xff;
    local_150[0x68] = 0xff;
    local_150[0x69] = 0xff;
    local_150[0x6a] = 0xff;
    local_150[0x6b] = 0xff;
    local_150[0x6c] = 0xff;
    local_150[0x6d] = 0xff;
    local_150[0x6e] = 0xff;
    local_150[0x6f] = 0xff;
    local_150[0x60] = 0xff;
    local_150[0x61] = 0xff;
    local_150[0x62] = 0xff;
    local_150[99] = 0xff;
    local_150[100] = 0xff;
    local_150[0x65] = 0xff;
    local_150[0x66] = 0xff;
    local_150[0x67] = 0xff;
    local_150[0x78] = 0xff;
    local_150[0x79] = 0xff;
    local_150[0x7a] = 0xff;
    local_150[0x7b] = 0xff;
    local_150[0x7c] = 0xff;
    local_150[0x7d] = 0xff;
    local_150[0x7e] = 0xff;
    local_150[0x7f] = 0xff;
    local_150[0x70] = 0xff;
    local_150[0x71] = 0xff;
    local_150[0x72] = 0xff;
    local_150[0x73] = 0xff;
    local_150[0x74] = 0xff;
    local_150[0x75] = 0xff;
    local_150[0x76] = 0xff;
    local_150[0x77] = 0xff;
    local_150[0x88] = 0xff;
    local_150[0x89] = 0xff;
    local_150[0x8a] = 0xff;
    local_150[0x8b] = 0xff;
    local_150[0x8c] = 0xff;
    local_150[0x8d] = 0xff;
    local_150[0x8e] = 0xff;
    local_150[0x8f] = 0xff;
    local_150[0x80] = 0xff;
    local_150[0x81] = 0xff;
    local_150[0x82] = 0xff;
    local_150[0x83] = 0xff;
    local_150[0x84] = 0xff;
    local_150[0x85] = 0xff;
    local_150[0x86] = 0xff;
    local_150[0x87] = 0xff;
    local_150[0x98] = 0xff;
    local_150[0x99] = 0xff;
    local_150[0x9a] = 0xff;
    local_150[0x9b] = 0xff;
    local_150[0x9c] = 0xff;
    local_150[0x9d] = 0xff;
    local_150[0x9e] = 0xff;
    local_150[0x9f] = 0xff;
    local_150[0x90] = 0xff;
    local_150[0x91] = 0xff;
    local_150[0x92] = 0xff;
    local_150[0x93] = 0xff;
    local_150[0x94] = 0xff;
    local_150[0x95] = 0xff;
    local_150[0x96] = 0xff;
    local_150[0x97] = 0xff;
    local_150[0xa8] = 0xff;
    local_150[0xa9] = 0xff;
    local_150[0xaa] = 0xff;
    local_150[0xab] = 0xff;
    local_150[0xac] = 0xff;
    local_150[0xad] = 0xff;
    local_150[0xae] = 0xff;
    local_150[0xaf] = 0xff;
    local_150[0xa0] = 0xff;
    local_150[0xa1] = 0xff;
    local_150[0xa2] = 0xff;
    local_150[0xa3] = 0xff;
    local_150[0xa4] = 0xff;
    local_150[0xa5] = 0xff;
    local_150[0xa6] = 0xff;
    local_150[0xa7] = 0xff;
    local_150[0xb8] = 0xff;
    local_150[0xb9] = 0xff;
    local_150[0xba] = 0xff;
    local_150[0xbb] = 0xff;
    local_150[0xbc] = 0xff;
    local_150[0xbd] = 0xff;
    local_150[0xbe] = 0xff;
    local_150[0xbf] = 0xff;
    local_150[0xb0] = 0xff;
    local_150[0xb1] = 0xff;
    local_150[0xb2] = 0xff;
    local_150[0xb3] = 0xff;
    local_150[0xb4] = 0xff;
    local_150[0xb5] = 0xff;
    local_150[0xb6] = 0xff;
    local_150[0xb7] = 0xff;
    local_150[200] = 0xff;
    local_150[0xc9] = 0xff;
    local_150[0xca] = 0xff;
    local_150[0xcb] = 0xff;
    local_150[0xcc] = 0xff;
    local_150[0xcd] = 0xff;
    local_150[0xce] = 0xff;
    local_150[0xcf] = 0xff;
    local_150[0xc0] = 0xff;
    local_150[0xc1] = 0xff;
    local_150[0xc2] = 0xff;
    local_150[0xc3] = 0xff;
    local_150[0xc4] = 0xff;
    local_150[0xc5] = 0xff;
    local_150[0xc6] = 0xff;
    local_150[199] = 0xff;
    local_150[0xd8] = 0xff;
    local_150[0xd9] = 0xff;
    local_150[0xda] = 0xff;
    local_150[0xdb] = 0xff;
    local_150[0xdc] = 0xff;
    local_150[0xdd] = 0xff;
    local_150[0xde] = 0xff;
    local_150[0xdf] = 0xff;
    local_150[0xd0] = 0xff;
    local_150[0xd1] = 0xff;
    local_150[0xd2] = 0xff;
    local_150[0xd3] = 0xff;
    local_150[0xd4] = 0xff;
    local_150[0xd5] = 0xff;
    local_150[0xd6] = 0xff;
    local_150[0xd7] = 0xff;
    local_150[0xe8] = 0xff;
    local_150[0xe9] = 0xff;
    local_150[0xea] = 0xff;
    local_150[0xeb] = 0xff;
    local_150[0xec] = 0xff;
    local_150[0xed] = 0xff;
    local_150[0xee] = 0xff;
    local_150[0xef] = 0xff;
    local_150[0xe0] = 0xff;
    local_150[0xe1] = 0xff;
    local_150[0xe2] = 0xff;
    local_150[0xe3] = 0xff;
    local_150[0xe4] = 0xff;
    local_150[0xe5] = 0xff;
    local_150[0xe6] = 0xff;
    local_150[0xe7] = 0xff;
    local_150[0xf8] = 0xff;
    local_150[0xf9] = 0xff;
    local_150[0xfa] = 0xff;
    local_150[0xfb] = 0xff;
    local_150[0xfc] = 0xff;
    local_150[0xfd] = 0xff;
    local_150[0xfe] = 0xff;
    local_150[0xff] = 0xff;
    local_150[0xf0] = 0xff;
    local_150[0xf1] = 0xff;
    local_150[0xf2] = 0xff;
    local_150[0xf3] = 0xff;
    local_150[0xf4] = 0xff;
    local_150[0xf5] = 0xff;
    local_150[0xf6] = 0xff;
    local_150[0xf7] = 0xff;
    local_150[(byte)*puVar21] = 0;
    *(uint *)((long)param_1 + 0x1c) = (uint)bVar1;
    *(undefined4 *)(param_1 + 4) = 0;
LAB_100015d98:
    while( true ) {
      if (uVar12 >> 0x18 == 0) {
        iVar15 = *(int *)((long)param_1 + 0x6c);
        uVar10 = (**(code **)param_1[0xf])();
        uVar10 = uVar10 | iVar15 << 8;
        uVar18 = param_1[0xd];
        *(uint *)(param_1 + 0xd) = (uint)uVar18 << 8;
        *(uint *)((long)param_1 + 0x6c) = uVar10;
        if (((uint)uVar18 >> 0x10 & 0xff) == 0) {
          uVar9 = (**(code **)param_1[0xf])();
          *(int *)(param_1 + 0xd) = (int)param_1[0xd] << 8;
          *(uint *)((long)param_1 + 0x6c) = uVar9 | uVar10 << 8;
        }
      }
      puVar19 = (ushort *)*param_1;
      uVar2 = *puVar19;
      iVar15 = (int)param_1[3];
      do {
        if (*(uint *)(puVar19 + 4) == 0) {
          *(int *)(param_1 + 3) = iVar15 + 1;
          uVar18 = 0xffffffff;
          goto LAB_100015ff0;
        }
        puVar19 = (ushort *)(param_1[8] + (ulong)*(uint *)(puVar19 + 4));
        uVar3 = *puVar19;
        iVar15 = iVar15 + 1;
      } while (uVar3 == uVar2);
      *(int *)(param_1 + 3) = iVar15;
      pbVar16 = (byte *)(param_1[8] + (ulong)*(uint *)(puVar19 + 2));
      uVar9 = (uint)(uVar3 >> 1);
      uVar10 = 0;
      if ((uVar3 & 1) != 0) {
        uVar10 = (uint)(local_150[*pbVar16] & pbVar16[1]);
      }
      pbVar16 = pbVar16 + (ulong)(uVar3 & 1) * 6;
      *param_1 = (ulong)puVar19;
      do {
        uVar10 = uVar10 + (local_150[*pbVar16] & pbVar16[1]) +
                 (uint)(local_150[pbVar16[6]] & pbVar16[7]);
        pbVar16 = pbVar16 + 0xc;
        uVar9 = uVar9 - 1;
      } while (uVar9 != 0);
      psVar11 = (short *)_Ppmd7_MakeEscFreq(param_1,uVar2,&local_154);
      uVar9 = local_154 + uVar10;
      uVar6 = *(uint *)((long)param_1 + 0x6c);
      uVar8 = 0;
      if (uVar9 != 0) {
        uVar8 = (uint)param_1[0xd] / uVar9;
      }
      *(uint *)(param_1 + 0xd) = uVar8;
      uVar12 = 0;
      if (uVar8 != 0) {
        uVar12 = uVar6 / uVar8;
      }
      if (uVar12 < uVar10) {
        pbVar16 = (byte *)(((ulong)*(uint *)(*param_1 + 4) + param_1[8]) - 6);
        uVar10 = uVar12;
        do {
          pbVar20 = pbVar16 + 6;
          bVar1 = pbVar16[7];
          uVar10 = uVar10 - (local_150[*pbVar20] & bVar1);
          pbVar16 = pbVar20;
        } while (-1 < (int)uVar10);
        iVar15 = uVar6 + ((bVar1 - uVar12) + uVar10) * uVar8;
        *(uint *)(param_1 + 0xd) = uVar8 * bVar1;
        *(int *)((long)param_1 + 0x6c) = iVar15;
        local_154 = uVar9;
        if (uVar8 * bVar1 >> 0x18 == 0) {
          uVar10 = (**(code **)param_1[0xf])();
          uVar10 = uVar10 | iVar15 * 0x100;
          uVar18 = param_1[0xd];
          *(uint *)(param_1 + 0xd) = (uint)uVar18 << 8;
          *(uint *)((long)param_1 + 0x6c) = uVar10;
          if (((uint)uVar18 >> 0x10 & 0xff) == 0) {
            uVar9 = (**(code **)param_1[0xf])();
            *(int *)(param_1 + 0xd) = (int)param_1[0xd] << 8;
            *(uint *)((long)param_1 + 0x6c) = uVar9 | uVar10 << 8;
          }
        }
        bVar1 = *(byte *)(psVar11 + 1);
        if ((bVar1 < 7) &&
           (cVar5 = *(char *)((long)psVar11 + 3) + -1, *(char *)((long)psVar11 + 3) = cVar5,
           cVar5 == '\0')) {
          *psVar11 = *psVar11 << 1;
          *(byte *)(psVar11 + 1) = bVar1 + 1;
          *(char *)((long)psVar11 + 3) = (char)(3 << (ulong)(bVar1 & 0x1f));
        }
        param_1[2] = (ulong)pbVar20;
        uVar18 = (ulong)*pbVar20;
        _Ppmd7_Update2(param_1);
        goto LAB_100015ff0;
      }
      if (uVar9 <= uVar12) break;
      *(uint *)(param_1 + 0xd) = uVar8 * local_154;
      *(uint *)((long)param_1 + 0x6c) = uVar6 - uVar8 * uVar10;
      *psVar11 = *psVar11 + (short)uVar9;
      lVar14 = (ulong)*(ushort *)*param_1 * 6;
      pbVar16 = (byte *)(param_1[8] + (ulong)*(uint *)((ushort *)*param_1 + 2));
      do {
        local_150[*pbVar16] = 0;
        lVar14 = lVar14 + -6;
        pbVar16 = pbVar16 + 6;
      } while (lVar14 != 0);
      uVar12 = (uint)param_1[0xd];
      local_154 = uVar9;
    }
  }
  else {
    uVar18 = param_1[8];
    uVar9 = *(uint *)(puVar19 + 2);
    pbVar16 = (byte *)(uVar18 + uVar9);
    uVar2 = puVar19[1];
    uVar10 = *(uint *)((long)param_1 + 0x6c);
    uVar6 = 0;
    if (uVar2 != 0) {
      uVar6 = (uint)param_1[0xd] / (uint)uVar2;
    }
    *(uint *)(param_1 + 0xd) = uVar6;
    uVar8 = 0;
    if (uVar6 != 0) {
      uVar8 = uVar10 / uVar6;
    }
    iVar15 = uVar8 - pbVar16[1];
    if (iVar15 < 0) {
      uVar6 = uVar6 * pbVar16[1];
      *(uint *)(param_1 + 0xd) = uVar6;
      if (uVar6 >> 0x18 == 0) {
        uVar9 = (**(code **)param_1[0xf])();
        uVar9 = uVar9 | uVar10 << 8;
        uVar18 = param_1[0xd];
        *(uint *)(param_1 + 0xd) = (uint)uVar18 << 8;
        *(uint *)((long)param_1 + 0x6c) = uVar9;
        if (((uint)uVar18 >> 0x10 & 0xff) == 0) {
          uVar10 = (**(code **)param_1[0xf])();
          *(int *)(param_1 + 0xd) = (int)param_1[0xd] << 8;
          *(uint *)((long)param_1 + 0x6c) = uVar10 | uVar9 << 8;
        }
      }
      param_1[2] = (ulong)pbVar16;
      uVar18 = (ulong)*pbVar16;
      _Ppmd7_Update1_0(param_1);
      goto LAB_100015ff0;
    }
    *(undefined4 *)(param_1 + 4) = 0;
    iVar17 = *puVar19 - 1;
    pbVar16 = (byte *)(uVar9 + uVar18);
    do {
      pbVar20 = pbVar16 + 6;
      iVar7 = iVar15 - (uint)pbVar16[7];
      if (iVar7 < 0) {
        iVar15 = uVar10 + (iVar15 - uVar8) * uVar6;
        uVar6 = uVar6 * pbVar16[7];
        *(uint *)(param_1 + 0xd) = uVar6;
        *(int *)((long)param_1 + 0x6c) = iVar15;
        if (uVar6 >> 0x18 == 0) {
          uVar10 = (**(code **)param_1[0xf])();
          uVar10 = uVar10 | iVar15 * 0x100;
          uVar18 = param_1[0xd];
          *(uint *)(param_1 + 0xd) = (uint)uVar18 << 8;
          *(uint *)((long)param_1 + 0x6c) = uVar10;
          if (((uint)uVar18 >> 0x10 & 0xff) == 0) {
            uVar9 = (**(code **)param_1[0xf])();
            *(int *)(param_1 + 0xd) = (int)param_1[0xd] << 8;
            *(uint *)((long)param_1 + 0x6c) = uVar9 | uVar10 << 8;
          }
        }
        param_1[2] = (ulong)pbVar20;
        uVar18 = (ulong)*pbVar20;
        _Ppmd7_Update1(param_1);
        goto LAB_100015ff0;
      }
      iVar17 = iVar17 + -1;
      iVar15 = iVar7;
      pbVar16 = pbVar20;
    } while (iVar17 != 0);
    uVar9 = local_154;
    if (uVar8 < uVar2) {
      uVar12 = ((uint)uVar2 - (uVar8 - iVar7)) * uVar6;
      *(uint *)(param_1 + 0xd) = uVar12;
      *(uint *)((long)param_1 + 0x6c) = uVar10 - (uVar8 - iVar7) * uVar6;
      *(uint *)(param_1 + 5) = *(byte *)param_1[2] + 0xc0 >> 5 & 8;
      local_150[8] = 0xff;
      local_150[9] = 0xff;
      local_150[10] = 0xff;
      local_150[0xb] = 0xff;
      local_150[0xc] = 0xff;
      local_150[0xd] = 0xff;
      local_150[0xe] = 0xff;
      local_150[0xf] = 0xff;
      local_150[0] = 0xff;
      local_150[1] = 0xff;
      local_150[2] = 0xff;
      local_150[3] = 0xff;
      local_150[4] = 0xff;
      local_150[5] = 0xff;
      local_150[6] = 0xff;
      local_150[7] = 0xff;
      local_150[0x18] = 0xff;
      local_150[0x19] = 0xff;
      local_150[0x1a] = 0xff;
      local_150[0x1b] = 0xff;
      local_150[0x1c] = 0xff;
      local_150[0x1d] = 0xff;
      local_150[0x1e] = 0xff;
      local_150[0x1f] = 0xff;
      local_150[0x10] = 0xff;
      local_150[0x11] = 0xff;
      local_150[0x12] = 0xff;
      local_150[0x13] = 0xff;
      local_150[0x14] = 0xff;
      local_150[0x15] = 0xff;
      local_150[0x16] = 0xff;
      local_150[0x17] = 0xff;
      local_150[0x28] = 0xff;
      local_150[0x29] = 0xff;
      local_150[0x2a] = 0xff;
      local_150[0x2b] = 0xff;
      local_150[0x2c] = 0xff;
      local_150[0x2d] = 0xff;
      local_150[0x2e] = 0xff;
      local_150[0x2f] = 0xff;
      local_150[0x20] = 0xff;
      local_150[0x21] = 0xff;
      local_150[0x22] = 0xff;
      local_150[0x23] = 0xff;
      local_150[0x24] = 0xff;
      local_150[0x25] = 0xff;
      local_150[0x26] = 0xff;
      local_150[0x27] = 0xff;
      local_150[0x38] = 0xff;
      local_150[0x39] = 0xff;
      local_150[0x3a] = 0xff;
      local_150[0x3b] = 0xff;
      local_150[0x3c] = 0xff;
      local_150[0x3d] = 0xff;
      local_150[0x3e] = 0xff;
      local_150[0x3f] = 0xff;
      local_150[0x30] = 0xff;
      local_150[0x31] = 0xff;
      local_150[0x32] = 0xff;
      local_150[0x33] = 0xff;
      local_150[0x34] = 0xff;
      local_150[0x35] = 0xff;
      local_150[0x36] = 0xff;
      local_150[0x37] = 0xff;
      local_150[0x48] = 0xff;
      local_150[0x49] = 0xff;
      local_150[0x4a] = 0xff;
      local_150[0x4b] = 0xff;
      local_150[0x4c] = 0xff;
      local_150[0x4d] = 0xff;
      local_150[0x4e] = 0xff;
      local_150[0x4f] = 0xff;
      local_150[0x40] = 0xff;
      local_150[0x41] = 0xff;
      local_150[0x42] = 0xff;
      local_150[0x43] = 0xff;
      local_150[0x44] = 0xff;
      local_150[0x45] = 0xff;
      local_150[0x46] = 0xff;
      local_150[0x47] = 0xff;
      local_150[0x58] = 0xff;
      local_150[0x59] = 0xff;
      local_150[0x5a] = 0xff;
      local_150[0x5b] = 0xff;
      local_150[0x5c] = 0xff;
      local_150[0x5d] = 0xff;
      local_150[0x5e] = 0xff;
      local_150[0x5f] = 0xff;
      local_150[0x50] = 0xff;
      local_150[0x51] = 0xff;
      local_150[0x52] = 0xff;
      local_150[0x53] = 0xff;
      local_150[0x54] = 0xff;
      local_150[0x55] = 0xff;
      local_150[0x56] = 0xff;
      local_150[0x57] = 0xff;
      local_150[0x68] = 0xff;
      local_150[0x69] = 0xff;
      local_150[0x6a] = 0xff;
      local_150[0x6b] = 0xff;
      local_150[0x6c] = 0xff;
      local_150[0x6d] = 0xff;
      local_150[0x6e] = 0xff;
      local_150[0x6f] = 0xff;
      local_150[0x60] = 0xff;
      local_150[0x61] = 0xff;
      local_150[0x62] = 0xff;
      local_150[99] = 0xff;
      local_150[100] = 0xff;
      local_150[0x65] = 0xff;
      local_150[0x66] = 0xff;
      local_150[0x67] = 0xff;
      local_150[0x78] = 0xff;
      local_150[0x79] = 0xff;
      local_150[0x7a] = 0xff;
      local_150[0x7b] = 0xff;
      local_150[0x7c] = 0xff;
      local_150[0x7d] = 0xff;
      local_150[0x7e] = 0xff;
      local_150[0x7f] = 0xff;
      local_150[0x70] = 0xff;
      local_150[0x71] = 0xff;
      local_150[0x72] = 0xff;
      local_150[0x73] = 0xff;
      local_150[0x74] = 0xff;
      local_150[0x75] = 0xff;
      local_150[0x76] = 0xff;
      local_150[0x77] = 0xff;
      local_150[0x88] = 0xff;
      local_150[0x89] = 0xff;
      local_150[0x8a] = 0xff;
      local_150[0x8b] = 0xff;
      local_150[0x8c] = 0xff;
      local_150[0x8d] = 0xff;
      local_150[0x8e] = 0xff;
      local_150[0x8f] = 0xff;
      local_150[0x80] = 0xff;
      local_150[0x81] = 0xff;
      local_150[0x82] = 0xff;
      local_150[0x83] = 0xff;
      local_150[0x84] = 0xff;
      local_150[0x85] = 0xff;
      local_150[0x86] = 0xff;
      local_150[0x87] = 0xff;
      local_150[0x98] = 0xff;
      local_150[0x99] = 0xff;
      local_150[0x9a] = 0xff;
      local_150[0x9b] = 0xff;
      local_150[0x9c] = 0xff;
      local_150[0x9d] = 0xff;
      local_150[0x9e] = 0xff;
      local_150[0x9f] = 0xff;
      local_150[0x90] = 0xff;
      local_150[0x91] = 0xff;
      local_150[0x92] = 0xff;
      local_150[0x93] = 0xff;
      local_150[0x94] = 0xff;
      local_150[0x95] = 0xff;
      local_150[0x96] = 0xff;
      local_150[0x97] = 0xff;
      local_150[0xa8] = 0xff;
      local_150[0xa9] = 0xff;
      local_150[0xaa] = 0xff;
      local_150[0xab] = 0xff;
      local_150[0xac] = 0xff;
      local_150[0xad] = 0xff;
      local_150[0xae] = 0xff;
      local_150[0xaf] = 0xff;
      local_150[0xa0] = 0xff;
      local_150[0xa1] = 0xff;
      local_150[0xa2] = 0xff;
      local_150[0xa3] = 0xff;
      local_150[0xa4] = 0xff;
      local_150[0xa5] = 0xff;
      local_150[0xa6] = 0xff;
      local_150[0xa7] = 0xff;
      local_150[0xb8] = 0xff;
      local_150[0xb9] = 0xff;
      local_150[0xba] = 0xff;
      local_150[0xbb] = 0xff;
      local_150[0xbc] = 0xff;
      local_150[0xbd] = 0xff;
      local_150[0xbe] = 0xff;
      local_150[0xbf] = 0xff;
      local_150[0xb0] = 0xff;
      local_150[0xb1] = 0xff;
      local_150[0xb2] = 0xff;
      local_150[0xb3] = 0xff;
      local_150[0xb4] = 0xff;
      local_150[0xb5] = 0xff;
      local_150[0xb6] = 0xff;
      local_150[0xb7] = 0xff;
      local_150[200] = 0xff;
      local_150[0xc9] = 0xff;
      local_150[0xca] = 0xff;
      local_150[0xcb] = 0xff;
      local_150[0xcc] = 0xff;
      local_150[0xcd] = 0xff;
      local_150[0xce] = 0xff;
      local_150[0xcf] = 0xff;
      local_150[0xc0] = 0xff;
      local_150[0xc1] = 0xff;
      local_150[0xc2] = 0xff;
      local_150[0xc3] = 0xff;
      local_150[0xc4] = 0xff;
      local_150[0xc5] = 0xff;
      local_150[0xc6] = 0xff;
      local_150[199] = 0xff;
      local_150[0xd8] = 0xff;
      local_150[0xd9] = 0xff;
      local_150[0xda] = 0xff;
      local_150[0xdb] = 0xff;
      local_150[0xdc] = 0xff;
      local_150[0xdd] = 0xff;
      local_150[0xde] = 0xff;
      local_150[0xdf] = 0xff;
      local_150[0xd0] = 0xff;
      local_150[0xd1] = 0xff;
      local_150[0xd2] = 0xff;
      local_150[0xd3] = 0xff;
      local_150[0xd4] = 0xff;
      local_150[0xd5] = 0xff;
      local_150[0xd6] = 0xff;
      local_150[0xd7] = 0xff;
      local_150[0xe8] = 0xff;
      local_150[0xe9] = 0xff;
      local_150[0xea] = 0xff;
      local_150[0xeb] = 0xff;
      local_150[0xec] = 0xff;
      local_150[0xed] = 0xff;
      local_150[0xee] = 0xff;
      local_150[0xef] = 0xff;
      local_150[0xe0] = 0xff;
      local_150[0xe1] = 0xff;
      local_150[0xe2] = 0xff;
      local_150[0xe3] = 0xff;
      local_150[0xe4] = 0xff;
      local_150[0xe5] = 0xff;
      local_150[0xe6] = 0xff;
      local_150[0xe7] = 0xff;
      local_150[0xf8] = 0xff;
      local_150[0xf9] = 0xff;
      local_150[0xfa] = 0xff;
      local_150[0xfb] = 0xff;
      local_150[0xfc] = 0xff;
      local_150[0xfd] = 0xff;
      local_150[0xfe] = 0xff;
      local_150[0xff] = 0xff;
      local_150[0xf0] = 0xff;
      local_150[0xf1] = 0xff;
      local_150[0xf2] = 0xff;
      local_150[0xf3] = 0xff;
      local_150[0xf4] = 0xff;
      local_150[0xf5] = 0xff;
      local_150[0xf6] = 0xff;
      local_150[0xf7] = 0xff;
      pbVar16 = (byte *)(uVar18 + *(uint *)(puVar19 + 2));
      local_150[*pbVar20] = 0;
      do {
        bVar1 = pbVar16[6];
        local_150[*pbVar16] = 0;
        local_150[bVar1] = 0;
        pbVar16 = pbVar16 + 0xc;
      } while (pbVar16 < pbVar20);
      goto LAB_100015d98;
    }
  }
  local_154 = uVar9;
  uVar18 = 0xfffffffe;
LAB_100015ff0:
  if (*(long *)PTR____stack_chk_guard_100180c30 != local_48) {
                    /* WARNING: Subroutine does not return */
    ___stack_chk_fail();
  }
  return uVar18;
}

