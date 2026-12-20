function _Ppmd8_EncodeSymbol @ 100019378


void _Ppmd8_EncodeSymbol(ulong *param_1,uint param_2)

{
  uint uVar1;
  byte bVar2;
  byte bVar3;
  char cVar4;
  ushort uVar5;
  ushort uVar6;
  short sVar7;
  long lVar8;
  short *psVar9;
  int iVar10;
  uint uVar11;
  char *pcVar12;
  uint uVar13;
  uint uVar14;
  byte *pbVar15;
  ulong uVar16;
  uint uVar17;
  byte *pbVar18;
  byte *pbVar19;
  byte *pbVar20;
  int local_154;
  byte local_150 [264];
  long local_48;
  
  local_48 = *(long *)PTR____stack_chk_guard_100180c30;
  pbVar19 = (byte *)*param_1;
  uVar11 = (uint)*pbVar19;
  if (*pbVar19 == 0) {
    lVar8 = (ulong)((int)param_1[4] + (*(int *)((long)param_1 + 0x2c) >> 0x1f) * -0x20 +
                    (uint)pbVar19[1] +
                   (uint)*(byte *)((long)param_1 +
                                  (ulong)*(byte *)(param_1[8] + (ulong)*(uint *)(pbVar19 + 8)) + 600
                                  )) * 2 +
            (ulong)*(byte *)((long)param_1 + (ulong)pbVar19[3] + 0x357) * 0x80;
    uVar5 = *(ushort *)((long)param_1 + lVar8 + 0x1070);
    uVar16 = param_1[0xd];
    uVar11 = ((uint)uVar16 >> 0xe) * (uint)uVar5;
    uVar14 = (uint)uVar5 - (uVar5 + 0x20 >> 7);
    uVar13 = (uint)pbVar19[2];
    sVar7 = (short)uVar14;
    if (param_2 == uVar13) {
      *(short *)((long)param_1 + lVar8 + 0x1070) = sVar7 + 0x80;
      *(uint *)(param_1 + 0xd) = uVar11;
      uVar14 = (uint)param_1[0xe];
      do {
        if ((uVar14 + uVar11 ^ uVar14) >> 0x18 != 0) {
          if (uVar11 >> 0xf != 0) goto LAB_1000197a8;
          *(uint *)(param_1 + 0xd) = -uVar14 & 0x7fff;
        }
        (**(code **)param_1[0xf])((undefined8 *)param_1[0xf],uVar14 >> 0x18);
        uVar11 = (int)param_1[0xd] << 8;
        *(uint *)(param_1 + 0xd) = uVar11;
        uVar14 = (int)param_1[0xe] << 8;
        *(uint *)(param_1 + 0xe) = uVar14;
      } while( true );
    }
    *(short *)((long)param_1 + lVar8 + 0x1070) = sVar7;
    bVar2 = *(byte *)((long)param_1 + (ulong)(uVar14 >> 10) + 0x45c);
    *(uint *)(param_1 + 0xe) = (int)param_1[0xe] + uVar11;
    uVar11 = ((uint)uVar16 & 0xffffc000) - uVar11;
    *(uint *)(param_1 + 0xd) = uVar11;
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
    local_150[uVar13] = 0;
    *(uint *)((long)param_1 + 0x1c) = (uint)bVar2;
    *(undefined4 *)(param_1 + 4) = 0;
    uVar14 = (uint)param_1[0xe];
  }
  else {
    uVar16 = param_1[8];
    uVar14 = *(uint *)(pbVar19 + 4);
    pbVar15 = (byte *)(uVar16 + uVar14);
    uVar1 = (uint)param_1[0xd];
    uVar13 = uVar1;
    if (*(ushort *)(pbVar19 + 2) <= uVar1) {
      uVar13 = (uint)*(ushort *)(pbVar19 + 2);
    }
    if (param_2 == *pbVar15) {
      uVar11 = 0;
      if (uVar13 != 0) {
        uVar11 = uVar1 / uVar13;
      }
      uVar11 = uVar11 * pbVar15[1];
      *(uint *)(param_1 + 0xd) = uVar11;
      uVar14 = (uint)param_1[0xe];
      do {
        if ((uVar14 + uVar11 ^ uVar14) >> 0x18 != 0) {
          if (uVar11 >> 0xf != 0) goto LAB_1000195b8;
          *(uint *)(param_1 + 0xd) = -uVar14 & 0x7fff;
        }
        (**(code **)param_1[0xf])((undefined8 *)param_1[0xf],uVar14 >> 0x18);
        uVar11 = (int)param_1[0xd] << 8;
        *(uint *)(param_1 + 0xd) = uVar11;
        uVar14 = (int)param_1[0xe] << 8;
        *(uint *)(param_1 + 0xe) = uVar14;
      } while( true );
    }
    *(undefined4 *)(param_1 + 4) = 0;
    uVar17 = (uint)pbVar15[1];
    pbVar15 = (byte *)(uVar14 + uVar16);
    do {
      pbVar20 = pbVar15 + 6;
      bVar2 = *pbVar20;
      bVar3 = pbVar15[7];
      if (param_2 == bVar2) {
        uVar11 = 0;
        if (uVar13 != 0) {
          uVar11 = uVar1 / uVar13;
        }
        uVar14 = (int)param_1[0xe] + uVar11 * uVar17;
        *(uint *)(param_1 + 0xe) = uVar14;
        uVar11 = uVar11 * bVar3;
        *(uint *)(param_1 + 0xd) = uVar11;
        goto LAB_100019844;
      }
      uVar17 = uVar17 + bVar3;
      uVar11 = uVar11 - 1;
      pbVar15 = pbVar20;
    } while (uVar11 != 0);
    uVar11 = 0;
    if (uVar13 != 0) {
      uVar11 = uVar1 / uVar13;
    }
    uVar14 = (int)param_1[0xe] + uVar11 * uVar17;
    *(uint *)(param_1 + 0xe) = uVar14;
    uVar11 = uVar11 * (uVar13 - uVar17);
    *(uint *)(param_1 + 0xd) = uVar11;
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
    pbVar19 = (byte *)(uVar16 + *(uint *)(pbVar19 + 4));
    local_150[(uint)bVar2] = 0;
    do {
      bVar2 = pbVar19[6];
      local_150[*pbVar19] = 0;
      local_150[bVar2] = 0;
      pbVar19 = pbVar19 + 0xc;
    } while (pbVar19 < pbVar20);
  }
  do {
    while ((uVar11 + uVar14 ^ uVar14) >> 0x18 == 0) {
LAB_100019674:
      (**(code **)param_1[0xf])((undefined8 *)param_1[0xf],uVar14 >> 0x18);
      uVar11 = (int)param_1[0xd] << 8;
      *(uint *)(param_1 + 0xd) = uVar11;
      uVar14 = (int)param_1[0xe] << 8;
      *(uint *)(param_1 + 0xe) = uVar14;
    }
    if (uVar11 >> 0xf == 0) {
      *(uint *)(param_1 + 0xd) = -uVar14 & 0x7fff;
      goto LAB_100019674;
    }
    pcVar12 = (char *)*param_1;
    cVar4 = *pcVar12;
    iVar10 = (int)param_1[3];
    do {
      if (*(uint *)(pcVar12 + 8) == 0) {
        *(int *)(param_1 + 3) = iVar10 + 1;
        goto LAB_1000199f8;
      }
      pcVar12 = (char *)(param_1[8] + (ulong)*(uint *)(pcVar12 + 8));
      iVar10 = iVar10 + 1;
    } while (*pcVar12 == cVar4);
    *(int *)(param_1 + 3) = iVar10;
    *param_1 = (ulong)pcVar12;
    psVar9 = (short *)_Ppmd8_MakeEscFreq(param_1,cVar4,&local_154);
    iVar10 = 0;
    uVar16 = param_1[8];
    pbVar18 = (byte *)*param_1;
    pbVar19 = (byte *)(uVar16 + *(uint *)(pbVar18 + 4));
    uVar11 = *pbVar18 + 1;
    pbVar20 = pbVar19 + (ulong)(uint)*pbVar18 * 6;
    pbVar15 = pbVar19;
    do {
      pbVar15 = pbVar15 + 6;
      bVar2 = pbVar19[1];
      if (param_2 == *pbVar19) {
        bVar3 = *(byte *)(psVar9 + 1);
        if ((bVar3 < 7) &&
           (cVar4 = *(char *)((long)psVar9 + 3) + -1, *(char *)((long)psVar9 + 3) = cVar4,
           cVar4 == '\0')) {
          *psVar9 = *psVar9 << 1;
          *(byte *)(psVar9 + 1) = bVar3 + 1;
          *(char *)((long)psVar9 + 3) = (char)(3 << (ulong)(bVar3 & 0x1f));
        }
        param_1[2] = (ulong)pbVar19;
        uVar14 = (-(uVar11 & 1) & (uint)bVar2) + iVar10 + local_154;
        if (1 < uVar11) {
          uVar13 = uVar11 >> 1;
          pbVar15 = pbVar15 + (ulong)(uVar11 & 1) * 6;
          do {
            uVar14 = uVar14 + (local_150[pbVar15[-6]] & pbVar15[-5]) +
                     (uint)(local_150[*pbVar15] & pbVar15[1]);
            pbVar15 = pbVar15 + 0xc;
            uVar13 = uVar13 - 1;
          } while (uVar13 != 0);
        }
        uVar11 = (uint)param_1[0xd];
        if (uVar11 <= uVar14) {
          uVar14 = uVar11;
        }
        uVar13 = 0;
        if (uVar14 != 0) {
          uVar13 = uVar11 / uVar14;
        }
        uVar11 = (int)param_1[0xe] + uVar13 * iVar10;
        *(uint *)(param_1 + 0xe) = uVar11;
        uVar13 = uVar13 * bVar2;
        *(uint *)(param_1 + 0xd) = uVar13;
        while ((uVar11 + uVar13 ^ uVar11) >> 0x18 == 0) {
LAB_1000199bc:
          (**(code **)param_1[0xf])((undefined8 *)param_1[0xf],uVar11 >> 0x18);
          uVar13 = (int)param_1[0xd] << 8;
          *(uint *)(param_1 + 0xd) = uVar13;
          uVar11 = (int)param_1[0xe] << 8;
          *(uint *)(param_1 + 0xe) = uVar11;
        }
        if (uVar13 >> 0xf == 0) {
          *(uint *)(param_1 + 0xd) = -uVar11 & 0x7fff;
          goto LAB_1000199bc;
        }
        _Ppmd8_Update2(param_1);
        goto LAB_1000199f8;
      }
      iVar10 = iVar10 + (uint)(local_150[(uint)*pbVar19] & bVar2);
      pbVar19 = pbVar19 + 6;
      uVar11 = uVar11 - 1;
    } while (uVar11 != 0);
    uVar13 = local_154 + iVar10;
    *psVar9 = *psVar9 + (short)uVar13;
    uVar14 = (uint)param_1[0xd];
    if (uVar14 <= uVar13) {
      uVar13 = uVar14;
    }
    uVar11 = 0;
    if (uVar13 != 0) {
      uVar11 = uVar14 / uVar13;
    }
    uVar14 = (int)param_1[0xe] + uVar11 * iVar10;
    *(uint *)(param_1 + 0xe) = uVar14;
    uVar11 = (uVar13 - iVar10) * uVar11;
    *(uint *)(param_1 + 0xd) = uVar11;
    pbVar19 = (byte *)(uVar16 + *(uint *)(pbVar18 + 4));
    local_150[*pbVar20] = 0;
    do {
      bVar2 = pbVar19[6];
      local_150[*pbVar19] = 0;
      local_150[bVar2] = 0;
      pbVar19 = pbVar19 + 0xc;
    } while (pbVar19 < pbVar20);
  } while( true );
LAB_1000195b8:
  param_1[2] = (ulong)pbVar15;
  if (*(long *)PTR____stack_chk_guard_100180c30 == local_48) {
    _Ppmd8_Update1_0(param_1);
    return;
  }
  goto LAB_100019a28;
LAB_100019844:
  if ((uVar14 + uVar11 ^ uVar14) >> 0x18 != 0) {
    if (uVar11 >> 0xf != 0) goto LAB_100019894;
    *(uint *)(param_1 + 0xd) = -uVar14 & 0x7fff;
  }
  (**(code **)param_1[0xf])((undefined8 *)param_1[0xf],uVar14 >> 0x18);
  uVar11 = (int)param_1[0xd] << 8;
  *(uint *)(param_1 + 0xd) = uVar11;
  uVar14 = (int)param_1[0xe] << 8;
  *(uint *)(param_1 + 0xe) = uVar14;
  goto LAB_100019844;
LAB_100019894:
  param_1[2] = (ulong)pbVar20;
  if (*(long *)PTR____stack_chk_guard_100180c30 == local_48) {
    _Ppmd8_Update1(param_1);
    return;
  }
  goto LAB_100019a28;
LAB_1000197a8:
  bVar2 = pbVar19[3];
  uVar16 = param_1[8];
  uVar5 = *(ushort *)(pbVar19 + 4);
  uVar6 = *(ushort *)(pbVar19 + 6);
  param_1[2] = (ulong)(pbVar19 + 2);
  *(undefined4 *)(param_1 + 4) = 1;
  *(int *)((long)param_1 + 0x2c) = *(int *)((long)param_1 + 0x2c) + 1;
  if (bVar2 < 0xc4) {
    bVar2 = bVar2 + 1;
  }
  pbVar19[3] = bVar2;
  if (((int)param_1[3] == 0) &&
     (uVar16 = uVar16 + (ulong)uVar6 * 0x10000 + (ulong)uVar5, param_1[0xc] <= uVar16)) {
    *param_1 = uVar16;
    param_1[1] = uVar16;
LAB_1000199f8:
    if (*(long *)PTR____stack_chk_guard_100180c30 == local_48) {
      return;
    }
  }
  else if (*(long *)PTR____stack_chk_guard_100180c30 == local_48) {
    _Ppmd8_UpdateModel(param_1);
    return;
  }
LAB_100019a28:
                    /* WARNING: Subroutine does not return */
  ___stack_chk_fail();
}

