function _Ppmd7z_EncodeSymbols @ 1000168fc


void _Ppmd7z_EncodeSymbols(ulong *param_1,byte *param_2,byte *param_3)

{
  long lVar1;
  long lVar2;
  byte bVar3;
  ushort uVar4;
  byte bVar5;
  char cVar6;
  ushort uVar7;
  uint uVar8;
  ulong uVar9;
  ulong uVar10;
  ulong uVar11;
  int iVar12;
  byte *pbVar13;
  uint uVar14;
  uint uVar15;
  ushort *puVar16;
  ulong *puVar17;
  byte *pbVar18;
  byte *pbVar19;
  ushort *puVar20;
  uint uVar21;
  ushort *puVar22;
  byte local_170 [256];
  long local_70;
  
  local_70 = *(long *)PTR____stack_chk_guard_100180c30;
  if (param_2 < param_3) {
    do {
      puVar22 = (ushort *)*param_1;
      uVar21 = (uint)*param_2;
      if (*puVar22 == 1) {
        puVar20 = puVar22 + 1;
        uVar7 = *puVar20;
        bVar3 = *(byte *)((long)puVar22 + 3);
        iVar12 = *(int *)((long)param_1 + 0x2c);
        uVar9 = param_1[8];
        bVar5 = *(byte *)((long)param_1 + (ulong)*(ushort *)(uVar9 + *(uint *)(puVar22 + 4)) + 0x1c7
                         );
        uVar8 = *(byte *)param_1[2] + 0xc0 >> 5 & 8;
        *(uint *)(param_1 + 5) = uVar8;
        puVar16 = (ushort *)
                  ((long)param_1 +
                  (ulong)((int)param_1[4] + (iVar12 >> 0x1f) * -0x20 +
                          ((byte)uVar7 + 0xc0 >> 4 & 0x10) + uVar8 + (uint)bVar5) * 2 +
                  (ulong)bVar3 * 0x80 + 0x99c);
        uVar4 = *puVar16;
        uVar10 = param_1[0xd];
        uVar8 = ((uint)uVar10 >> 0xe) * (uint)uVar4;
        uVar14 = (uint)uVar4 - (uVar4 + 0x20 >> 7);
        uVar4 = (ushort)uVar14;
        if (uVar21 != (byte)uVar7) {
          *puVar16 = uVar4;
          bVar3 = *(byte *)((long)param_1 + (ulong)(uVar14 >> 10) + 0x3c8);
          param_1[0xe] = param_1[0xe] + (ulong)uVar8;
          uVar8 = (uint)uVar10 - uVar8;
          *(uint *)(param_1 + 0xd) = uVar8;
          local_170[8] = 0xff;
          local_170[9] = 0xff;
          local_170[10] = 0xff;
          local_170[0xb] = 0xff;
          local_170[0xc] = 0xff;
          local_170[0xd] = 0xff;
          local_170[0xe] = 0xff;
          local_170[0xf] = 0xff;
          local_170[0] = 0xff;
          local_170[1] = 0xff;
          local_170[2] = 0xff;
          local_170[3] = 0xff;
          local_170[4] = 0xff;
          local_170[5] = 0xff;
          local_170[6] = 0xff;
          local_170[7] = 0xff;
          local_170[0x18] = 0xff;
          local_170[0x19] = 0xff;
          local_170[0x1a] = 0xff;
          local_170[0x1b] = 0xff;
          local_170[0x1c] = 0xff;
          local_170[0x1d] = 0xff;
          local_170[0x1e] = 0xff;
          local_170[0x1f] = 0xff;
          local_170[0x10] = 0xff;
          local_170[0x11] = 0xff;
          local_170[0x12] = 0xff;
          local_170[0x13] = 0xff;
          local_170[0x14] = 0xff;
          local_170[0x15] = 0xff;
          local_170[0x16] = 0xff;
          local_170[0x17] = 0xff;
          local_170[0x28] = 0xff;
          local_170[0x29] = 0xff;
          local_170[0x2a] = 0xff;
          local_170[0x2b] = 0xff;
          local_170[0x2c] = 0xff;
          local_170[0x2d] = 0xff;
          local_170[0x2e] = 0xff;
          local_170[0x2f] = 0xff;
          local_170[0x20] = 0xff;
          local_170[0x21] = 0xff;
          local_170[0x22] = 0xff;
          local_170[0x23] = 0xff;
          local_170[0x24] = 0xff;
          local_170[0x25] = 0xff;
          local_170[0x26] = 0xff;
          local_170[0x27] = 0xff;
          local_170[0x38] = 0xff;
          local_170[0x39] = 0xff;
          local_170[0x3a] = 0xff;
          local_170[0x3b] = 0xff;
          local_170[0x3c] = 0xff;
          local_170[0x3d] = 0xff;
          local_170[0x3e] = 0xff;
          local_170[0x3f] = 0xff;
          local_170[0x30] = 0xff;
          local_170[0x31] = 0xff;
          local_170[0x32] = 0xff;
          local_170[0x33] = 0xff;
          local_170[0x34] = 0xff;
          local_170[0x35] = 0xff;
          local_170[0x36] = 0xff;
          local_170[0x37] = 0xff;
          local_170[0x48] = 0xff;
          local_170[0x49] = 0xff;
          local_170[0x4a] = 0xff;
          local_170[0x4b] = 0xff;
          local_170[0x4c] = 0xff;
          local_170[0x4d] = 0xff;
          local_170[0x4e] = 0xff;
          local_170[0x4f] = 0xff;
          local_170[0x40] = 0xff;
          local_170[0x41] = 0xff;
          local_170[0x42] = 0xff;
          local_170[0x43] = 0xff;
          local_170[0x44] = 0xff;
          local_170[0x45] = 0xff;
          local_170[0x46] = 0xff;
          local_170[0x47] = 0xff;
          local_170[0x58] = 0xff;
          local_170[0x59] = 0xff;
          local_170[0x5a] = 0xff;
          local_170[0x5b] = 0xff;
          local_170[0x5c] = 0xff;
          local_170[0x5d] = 0xff;
          local_170[0x5e] = 0xff;
          local_170[0x5f] = 0xff;
          local_170[0x50] = 0xff;
          local_170[0x51] = 0xff;
          local_170[0x52] = 0xff;
          local_170[0x53] = 0xff;
          local_170[0x54] = 0xff;
          local_170[0x55] = 0xff;
          local_170[0x56] = 0xff;
          local_170[0x57] = 0xff;
          local_170[0x68] = 0xff;
          local_170[0x69] = 0xff;
          local_170[0x6a] = 0xff;
          local_170[0x6b] = 0xff;
          local_170[0x6c] = 0xff;
          local_170[0x6d] = 0xff;
          local_170[0x6e] = 0xff;
          local_170[0x6f] = 0xff;
          local_170[0x60] = 0xff;
          local_170[0x61] = 0xff;
          local_170[0x62] = 0xff;
          local_170[99] = 0xff;
          local_170[100] = 0xff;
          local_170[0x65] = 0xff;
          local_170[0x66] = 0xff;
          local_170[0x67] = 0xff;
          local_170[0x78] = 0xff;
          local_170[0x79] = 0xff;
          local_170[0x7a] = 0xff;
          local_170[0x7b] = 0xff;
          local_170[0x7c] = 0xff;
          local_170[0x7d] = 0xff;
          local_170[0x7e] = 0xff;
          local_170[0x7f] = 0xff;
          local_170[0x70] = 0xff;
          local_170[0x71] = 0xff;
          local_170[0x72] = 0xff;
          local_170[0x73] = 0xff;
          local_170[0x74] = 0xff;
          local_170[0x75] = 0xff;
          local_170[0x76] = 0xff;
          local_170[0x77] = 0xff;
          local_170[0x88] = 0xff;
          local_170[0x89] = 0xff;
          local_170[0x8a] = 0xff;
          local_170[0x8b] = 0xff;
          local_170[0x8c] = 0xff;
          local_170[0x8d] = 0xff;
          local_170[0x8e] = 0xff;
          local_170[0x8f] = 0xff;
          local_170[0x80] = 0xff;
          local_170[0x81] = 0xff;
          local_170[0x82] = 0xff;
          local_170[0x83] = 0xff;
          local_170[0x84] = 0xff;
          local_170[0x85] = 0xff;
          local_170[0x86] = 0xff;
          local_170[0x87] = 0xff;
          local_170[0x98] = 0xff;
          local_170[0x99] = 0xff;
          local_170[0x9a] = 0xff;
          local_170[0x9b] = 0xff;
          local_170[0x9c] = 0xff;
          local_170[0x9d] = 0xff;
          local_170[0x9e] = 0xff;
          local_170[0x9f] = 0xff;
          local_170[0x90] = 0xff;
          local_170[0x91] = 0xff;
          local_170[0x92] = 0xff;
          local_170[0x93] = 0xff;
          local_170[0x94] = 0xff;
          local_170[0x95] = 0xff;
          local_170[0x96] = 0xff;
          local_170[0x97] = 0xff;
          local_170[0xa8] = 0xff;
          local_170[0xa9] = 0xff;
          local_170[0xaa] = 0xff;
          local_170[0xab] = 0xff;
          local_170[0xac] = 0xff;
          local_170[0xad] = 0xff;
          local_170[0xae] = 0xff;
          local_170[0xaf] = 0xff;
          local_170[0xa0] = 0xff;
          local_170[0xa1] = 0xff;
          local_170[0xa2] = 0xff;
          local_170[0xa3] = 0xff;
          local_170[0xa4] = 0xff;
          local_170[0xa5] = 0xff;
          local_170[0xa6] = 0xff;
          local_170[0xa7] = 0xff;
          local_170[0xb8] = 0xff;
          local_170[0xb9] = 0xff;
          local_170[0xba] = 0xff;
          local_170[0xbb] = 0xff;
          local_170[0xbc] = 0xff;
          local_170[0xbd] = 0xff;
          local_170[0xbe] = 0xff;
          local_170[0xbf] = 0xff;
          local_170[0xb0] = 0xff;
          local_170[0xb1] = 0xff;
          local_170[0xb2] = 0xff;
          local_170[0xb3] = 0xff;
          local_170[0xb4] = 0xff;
          local_170[0xb5] = 0xff;
          local_170[0xb6] = 0xff;
          local_170[0xb7] = 0xff;
          local_170[200] = 0xff;
          local_170[0xc9] = 0xff;
          local_170[0xca] = 0xff;
          local_170[0xcb] = 0xff;
          local_170[0xcc] = 0xff;
          local_170[0xcd] = 0xff;
          local_170[0xce] = 0xff;
          local_170[0xcf] = 0xff;
          local_170[0xc0] = 0xff;
          local_170[0xc1] = 0xff;
          local_170[0xc2] = 0xff;
          local_170[0xc3] = 0xff;
          local_170[0xc4] = 0xff;
          local_170[0xc5] = 0xff;
          local_170[0xc6] = 0xff;
          local_170[199] = 0xff;
          local_170[0xd8] = 0xff;
          local_170[0xd9] = 0xff;
          local_170[0xda] = 0xff;
          local_170[0xdb] = 0xff;
          local_170[0xdc] = 0xff;
          local_170[0xdd] = 0xff;
          local_170[0xde] = 0xff;
          local_170[0xdf] = 0xff;
          local_170[0xd0] = 0xff;
          local_170[0xd1] = 0xff;
          local_170[0xd2] = 0xff;
          local_170[0xd3] = 0xff;
          local_170[0xd4] = 0xff;
          local_170[0xd5] = 0xff;
          local_170[0xd6] = 0xff;
          local_170[0xd7] = 0xff;
          local_170[0xe8] = 0xff;
          local_170[0xe9] = 0xff;
          local_170[0xea] = 0xff;
          local_170[0xeb] = 0xff;
          local_170[0xec] = 0xff;
          local_170[0xed] = 0xff;
          local_170[0xee] = 0xff;
          local_170[0xef] = 0xff;
          local_170[0xe0] = 0xff;
          local_170[0xe1] = 0xff;
          local_170[0xe2] = 0xff;
          local_170[0xe3] = 0xff;
          local_170[0xe4] = 0xff;
          local_170[0xe5] = 0xff;
          local_170[0xe6] = 0xff;
          local_170[0xe7] = 0xff;
          local_170[0xf8] = 0xff;
          local_170[0xf9] = 0xff;
          local_170[0xfa] = 0xff;
          local_170[0xfb] = 0xff;
          local_170[0xfc] = 0xff;
          local_170[0xfd] = 0xff;
          local_170[0xfe] = 0xff;
          local_170[0xff] = 0xff;
          local_170[0xf0] = 0xff;
          local_170[0xf1] = 0xff;
          local_170[0xf2] = 0xff;
          local_170[0xf3] = 0xff;
          local_170[0xf4] = 0xff;
          local_170[0xf5] = 0xff;
          local_170[0xf6] = 0xff;
          local_170[0xf7] = 0xff;
          local_170[(byte)*puVar20] = 0;
          *(uint *)((long)param_1 + 0x1c) = (uint)bVar3;
          *(undefined4 *)(param_1 + 4) = 0;
          goto LAB_100016c08;
        }
        *puVar16 = uVar4 + 0x80;
        *(uint *)(param_1 + 0xd) = uVar8;
        if (uVar8 >> 0x18 == 0) {
          *(uint *)(param_1 + 0xd) = uVar8 * 0x100;
          _Ppmd7z_RangeEnc_ShiftLow(param_1);
          uVar9 = param_1[8];
          iVar12 = *(int *)((long)param_1 + 0x2c);
        }
        bVar3 = *(byte *)((long)puVar22 + 3);
        uVar4 = puVar22[2];
        uVar7 = puVar22[3];
        param_1[2] = (ulong)puVar20;
        *(undefined4 *)(param_1 + 4) = 1;
        *(int *)((long)param_1 + 0x2c) = iVar12 + 1;
        *(byte *)((long)puVar22 + 3) = bVar3 + (char)(((bVar3 ^ 0xffffffff) & 0x80) >> 7);
        if (((int)param_1[3] == 0) &&
           (uVar10 = uVar9 + (ulong)uVar7 * 0x10000 + (ulong)uVar4, param_1[0xb] < uVar10)) {
          *param_1 = uVar10;
          param_1[1] = uVar10;
        }
        else {
          _Ppmd7_UpdateModel(param_1);
        }
      }
      else {
        pbVar13 = (byte *)(param_1[8] + (ulong)*(uint *)(puVar22 + 2));
        uVar8 = 0;
        if (puVar22[1] != 0) {
          uVar8 = (uint)param_1[0xd] / (uint)puVar22[1];
        }
        *(uint *)(param_1 + 0xd) = uVar8;
        if (uVar21 != *pbVar13) {
          *(undefined4 *)(param_1 + 4) = 0;
          uVar14 = (uint)pbVar13[1];
          iVar12 = *puVar22 - 1;
          do {
            pbVar19 = pbVar13 + 6;
            bVar3 = pbVar13[7];
            if (uVar21 == *pbVar19) {
              param_1[0xe] = param_1[0xe] + (ulong)(uVar14 * uVar8);
              uVar8 = uVar8 * bVar3;
              *(uint *)(param_1 + 0xd) = uVar8;
              if (uVar8 >> 0x18 == 0) {
                *(uint *)(param_1 + 0xd) = uVar8 * 0x100;
                _Ppmd7z_RangeEnc_ShiftLow(param_1);
                if ((uint)param_1[0xd] >> 0x18 == 0) {
                  *(uint *)(param_1 + 0xd) = (uint)param_1[0xd] << 8;
                  _Ppmd7z_RangeEnc_ShiftLow(param_1);
                }
              }
              param_1[2] = (ulong)pbVar19;
              _Ppmd7_Update1(param_1);
              goto LAB_100016f1c;
            }
            uVar14 = uVar14 + bVar3;
            iVar12 = iVar12 + -1;
            pbVar13 = pbVar19;
          } while (iVar12 != 0);
          uVar4 = puVar22[1];
          param_1[0xe] = param_1[0xe] + (ulong)(uVar14 * uVar8);
          uVar8 = (uVar4 - uVar14) * uVar8;
          *(uint *)(param_1 + 0xd) = uVar8;
          *(uint *)(param_1 + 5) = *(byte *)param_1[2] + 0xc0 >> 5 & 8;
          local_170[8] = 0xff;
          local_170[9] = 0xff;
          local_170[10] = 0xff;
          local_170[0xb] = 0xff;
          local_170[0xc] = 0xff;
          local_170[0xd] = 0xff;
          local_170[0xe] = 0xff;
          local_170[0xf] = 0xff;
          local_170[0] = 0xff;
          local_170[1] = 0xff;
          local_170[2] = 0xff;
          local_170[3] = 0xff;
          local_170[4] = 0xff;
          local_170[5] = 0xff;
          local_170[6] = 0xff;
          local_170[7] = 0xff;
          local_170[0x18] = 0xff;
          local_170[0x19] = 0xff;
          local_170[0x1a] = 0xff;
          local_170[0x1b] = 0xff;
          local_170[0x1c] = 0xff;
          local_170[0x1d] = 0xff;
          local_170[0x1e] = 0xff;
          local_170[0x1f] = 0xff;
          local_170[0x10] = 0xff;
          local_170[0x11] = 0xff;
          local_170[0x12] = 0xff;
          local_170[0x13] = 0xff;
          local_170[0x14] = 0xff;
          local_170[0x15] = 0xff;
          local_170[0x16] = 0xff;
          local_170[0x17] = 0xff;
          local_170[0x28] = 0xff;
          local_170[0x29] = 0xff;
          local_170[0x2a] = 0xff;
          local_170[0x2b] = 0xff;
          local_170[0x2c] = 0xff;
          local_170[0x2d] = 0xff;
          local_170[0x2e] = 0xff;
          local_170[0x2f] = 0xff;
          local_170[0x20] = 0xff;
          local_170[0x21] = 0xff;
          local_170[0x22] = 0xff;
          local_170[0x23] = 0xff;
          local_170[0x24] = 0xff;
          local_170[0x25] = 0xff;
          local_170[0x26] = 0xff;
          local_170[0x27] = 0xff;
          local_170[0x38] = 0xff;
          local_170[0x39] = 0xff;
          local_170[0x3a] = 0xff;
          local_170[0x3b] = 0xff;
          local_170[0x3c] = 0xff;
          local_170[0x3d] = 0xff;
          local_170[0x3e] = 0xff;
          local_170[0x3f] = 0xff;
          local_170[0x30] = 0xff;
          local_170[0x31] = 0xff;
          local_170[0x32] = 0xff;
          local_170[0x33] = 0xff;
          local_170[0x34] = 0xff;
          local_170[0x35] = 0xff;
          local_170[0x36] = 0xff;
          local_170[0x37] = 0xff;
          local_170[0x48] = 0xff;
          local_170[0x49] = 0xff;
          local_170[0x4a] = 0xff;
          local_170[0x4b] = 0xff;
          local_170[0x4c] = 0xff;
          local_170[0x4d] = 0xff;
          local_170[0x4e] = 0xff;
          local_170[0x4f] = 0xff;
          local_170[0x40] = 0xff;
          local_170[0x41] = 0xff;
          local_170[0x42] = 0xff;
          local_170[0x43] = 0xff;
          local_170[0x44] = 0xff;
          local_170[0x45] = 0xff;
          local_170[0x46] = 0xff;
          local_170[0x47] = 0xff;
          local_170[0x58] = 0xff;
          local_170[0x59] = 0xff;
          local_170[0x5a] = 0xff;
          local_170[0x5b] = 0xff;
          local_170[0x5c] = 0xff;
          local_170[0x5d] = 0xff;
          local_170[0x5e] = 0xff;
          local_170[0x5f] = 0xff;
          local_170[0x50] = 0xff;
          local_170[0x51] = 0xff;
          local_170[0x52] = 0xff;
          local_170[0x53] = 0xff;
          local_170[0x54] = 0xff;
          local_170[0x55] = 0xff;
          local_170[0x56] = 0xff;
          local_170[0x57] = 0xff;
          local_170[0x68] = 0xff;
          local_170[0x69] = 0xff;
          local_170[0x6a] = 0xff;
          local_170[0x6b] = 0xff;
          local_170[0x6c] = 0xff;
          local_170[0x6d] = 0xff;
          local_170[0x6e] = 0xff;
          local_170[0x6f] = 0xff;
          local_170[0x60] = 0xff;
          local_170[0x61] = 0xff;
          local_170[0x62] = 0xff;
          local_170[99] = 0xff;
          local_170[100] = 0xff;
          local_170[0x65] = 0xff;
          local_170[0x66] = 0xff;
          local_170[0x67] = 0xff;
          local_170[0x78] = 0xff;
          local_170[0x79] = 0xff;
          local_170[0x7a] = 0xff;
          local_170[0x7b] = 0xff;
          local_170[0x7c] = 0xff;
          local_170[0x7d] = 0xff;
          local_170[0x7e] = 0xff;
          local_170[0x7f] = 0xff;
          local_170[0x70] = 0xff;
          local_170[0x71] = 0xff;
          local_170[0x72] = 0xff;
          local_170[0x73] = 0xff;
          local_170[0x74] = 0xff;
          local_170[0x75] = 0xff;
          local_170[0x76] = 0xff;
          local_170[0x77] = 0xff;
          local_170[0x88] = 0xff;
          local_170[0x89] = 0xff;
          local_170[0x8a] = 0xff;
          local_170[0x8b] = 0xff;
          local_170[0x8c] = 0xff;
          local_170[0x8d] = 0xff;
          local_170[0x8e] = 0xff;
          local_170[0x8f] = 0xff;
          local_170[0x80] = 0xff;
          local_170[0x81] = 0xff;
          local_170[0x82] = 0xff;
          local_170[0x83] = 0xff;
          local_170[0x84] = 0xff;
          local_170[0x85] = 0xff;
          local_170[0x86] = 0xff;
          local_170[0x87] = 0xff;
          local_170[0x98] = 0xff;
          local_170[0x99] = 0xff;
          local_170[0x9a] = 0xff;
          local_170[0x9b] = 0xff;
          local_170[0x9c] = 0xff;
          local_170[0x9d] = 0xff;
          local_170[0x9e] = 0xff;
          local_170[0x9f] = 0xff;
          local_170[0x90] = 0xff;
          local_170[0x91] = 0xff;
          local_170[0x92] = 0xff;
          local_170[0x93] = 0xff;
          local_170[0x94] = 0xff;
          local_170[0x95] = 0xff;
          local_170[0x96] = 0xff;
          local_170[0x97] = 0xff;
          local_170[0xa8] = 0xff;
          local_170[0xa9] = 0xff;
          local_170[0xaa] = 0xff;
          local_170[0xab] = 0xff;
          local_170[0xac] = 0xff;
          local_170[0xad] = 0xff;
          local_170[0xae] = 0xff;
          local_170[0xaf] = 0xff;
          local_170[0xa0] = 0xff;
          local_170[0xa1] = 0xff;
          local_170[0xa2] = 0xff;
          local_170[0xa3] = 0xff;
          local_170[0xa4] = 0xff;
          local_170[0xa5] = 0xff;
          local_170[0xa6] = 0xff;
          local_170[0xa7] = 0xff;
          local_170[0xb8] = 0xff;
          local_170[0xb9] = 0xff;
          local_170[0xba] = 0xff;
          local_170[0xbb] = 0xff;
          local_170[0xbc] = 0xff;
          local_170[0xbd] = 0xff;
          local_170[0xbe] = 0xff;
          local_170[0xbf] = 0xff;
          local_170[0xb0] = 0xff;
          local_170[0xb1] = 0xff;
          local_170[0xb2] = 0xff;
          local_170[0xb3] = 0xff;
          local_170[0xb4] = 0xff;
          local_170[0xb5] = 0xff;
          local_170[0xb6] = 0xff;
          local_170[0xb7] = 0xff;
          local_170[200] = 0xff;
          local_170[0xc9] = 0xff;
          local_170[0xca] = 0xff;
          local_170[0xcb] = 0xff;
          local_170[0xcc] = 0xff;
          local_170[0xcd] = 0xff;
          local_170[0xce] = 0xff;
          local_170[0xcf] = 0xff;
          local_170[0xc0] = 0xff;
          local_170[0xc1] = 0xff;
          local_170[0xc2] = 0xff;
          local_170[0xc3] = 0xff;
          local_170[0xc4] = 0xff;
          local_170[0xc5] = 0xff;
          local_170[0xc6] = 0xff;
          local_170[199] = 0xff;
          local_170[0xd8] = 0xff;
          local_170[0xd9] = 0xff;
          local_170[0xda] = 0xff;
          local_170[0xdb] = 0xff;
          local_170[0xdc] = 0xff;
          local_170[0xdd] = 0xff;
          local_170[0xde] = 0xff;
          local_170[0xdf] = 0xff;
          local_170[0xd0] = 0xff;
          local_170[0xd1] = 0xff;
          local_170[0xd2] = 0xff;
          local_170[0xd3] = 0xff;
          local_170[0xd4] = 0xff;
          local_170[0xd5] = 0xff;
          local_170[0xd6] = 0xff;
          local_170[0xd7] = 0xff;
          local_170[0xe8] = 0xff;
          local_170[0xe9] = 0xff;
          local_170[0xea] = 0xff;
          local_170[0xeb] = 0xff;
          local_170[0xec] = 0xff;
          local_170[0xed] = 0xff;
          local_170[0xee] = 0xff;
          local_170[0xef] = 0xff;
          local_170[0xe0] = 0xff;
          local_170[0xe1] = 0xff;
          local_170[0xe2] = 0xff;
          local_170[0xe3] = 0xff;
          local_170[0xe4] = 0xff;
          local_170[0xe5] = 0xff;
          local_170[0xe6] = 0xff;
          local_170[0xe7] = 0xff;
          local_170[0xf8] = 0xff;
          local_170[0xf9] = 0xff;
          local_170[0xfa] = 0xff;
          local_170[0xfb] = 0xff;
          local_170[0xfc] = 0xff;
          local_170[0xfd] = 0xff;
          local_170[0xfe] = 0xff;
          local_170[0xff] = 0xff;
          local_170[0xf0] = 0xff;
          local_170[0xf1] = 0xff;
          local_170[0xf2] = 0xff;
          local_170[0xf3] = 0xff;
          local_170[0xf4] = 0xff;
          local_170[0xf5] = 0xff;
          local_170[0xf6] = 0xff;
          local_170[0xf7] = 0xff;
          pbVar13 = (byte *)(param_1[8] + (ulong)*(uint *)(puVar22 + 2));
          local_170[*pbVar19] = 0;
          do {
            bVar3 = pbVar13[6];
            local_170[*pbVar13] = 0;
            local_170[bVar3] = 0;
            pbVar13 = pbVar13 + 0xc;
          } while (pbVar13 < pbVar19);
LAB_100016c08:
          if (uVar8 >> 0x18 == 0) {
            *(uint *)(param_1 + 0xd) = uVar8 << 8;
            _Ppmd7z_RangeEnc_ShiftLow(param_1);
            if ((uint)param_1[0xd] >> 0x18 == 0) {
              *(uint *)(param_1 + 0xd) = (uint)param_1[0xd] << 8;
              _Ppmd7z_RangeEnc_ShiftLow(param_1);
            }
          }
          puVar22 = (ushort *)*param_1;
          uVar4 = *puVar22;
          iVar12 = (int)param_1[3];
          do {
            if (*(uint *)(puVar22 + 4) == 0) {
              *(int *)(param_1 + 3) = iVar12 + 1;
              goto LAB_100016f1c;
            }
            uVar9 = param_1[8];
            puVar22 = (ushort *)(uVar9 + *(uint *)(puVar22 + 4));
            uVar7 = *puVar22;
            uVar10 = (ulong)uVar7;
            iVar12 = iVar12 + 1;
            uVar8 = (uint)uVar7 - (uint)uVar4;
          } while (uVar8 == 0);
          *(int *)(param_1 + 3) = iVar12;
          *param_1 = (ulong)puVar22;
          uVar14 = (uint)uVar7;
          if (uVar7 == 0x100) {
            uVar15 = 1;
            puVar17 = param_1 + 0x7b;
          }
          else {
            lVar1 = 8;
            if (uVar14 * 0xb <= (uint)puVar22[1]) {
              lVar1 = 0;
            }
            lVar2 = 0x10;
            if (uVar4 <= uVar8) {
              lVar2 = 0;
            }
            puVar17 = (ulong *)((long)param_1 +
                               lVar1 + lVar2 +
                               (ulong)(uVar8 < *(ushort *)(uVar9 + *(uint *)(puVar22 + 4)) - uVar14)
                               * 4 + (ulong)(uint)param_1[5] * 4 +
                                     (ulong)*(byte *)((long)param_1 + (ulong)uVar8 + 0x2c7) * 0x40 +
                                     0x3dc);
            uVar4 = (ushort)*puVar17 >> (ulong)(*(byte *)((long)puVar17 + 2) & 0x1f);
            uVar15 = (uint)uVar4;
            *(ushort *)puVar17 = (ushort)*puVar17 - uVar4;
            if (uVar15 < 2) {
              uVar15 = 1;
            }
          }
          iVar12 = 0;
          pbVar13 = (byte *)(uVar9 + *(uint *)(puVar22 + 2));
          pbVar18 = pbVar13 + (ulong)(uVar14 - 1) * 6;
          uVar11 = uVar10;
          pbVar19 = pbVar13;
LAB_100016d1c:
          pbVar19 = pbVar19 + 6;
          bVar3 = pbVar13[1];
          uVar8 = (uint)uVar10;
          if (uVar21 != *pbVar13) goto code_r0x000100016d2c;
          bVar5 = *(byte *)((long)puVar17 + 2);
          if ((bVar5 < 7) &&
             (cVar6 = *(char *)((long)puVar17 + 3) + -1, *(char *)((long)puVar17 + 3) = cVar6,
             cVar6 == '\0')) {
            *(short *)puVar17 = (short)*puVar17 << 1;
            *(byte *)((long)puVar17 + 2) = bVar5 + 1;
            *(char *)((long)puVar17 + 3) = (char)(3 << (ulong)(bVar5 & 0x1f));
          }
          param_1[2] = (ulong)pbVar13;
          uVar21 = iVar12 + uVar15 + (-(uVar8 & 1) & (uint)bVar3);
          if (1 < uVar8) {
            uVar8 = uVar8 >> 1;
            pbVar19 = pbVar19 + (uVar11 & 1) * 6;
            do {
              uVar21 = uVar21 + (local_170[pbVar19[-6]] & pbVar19[-5]) +
                       (uint)(local_170[*pbVar19] & pbVar19[1]);
              pbVar19 = pbVar19 + 0xc;
              uVar8 = uVar8 - 1;
            } while (uVar8 != 0);
          }
          uVar8 = 0;
          if (uVar21 != 0) {
            uVar8 = (uint)param_1[0xd] / uVar21;
          }
          param_1[0xe] = param_1[0xe] + (ulong)(uVar8 * iVar12);
          uVar8 = uVar8 * bVar3;
          *(uint *)(param_1 + 0xd) = uVar8;
          if (uVar8 >> 0x18 == 0) {
            *(uint *)(param_1 + 0xd) = uVar8 * 0x100;
            _Ppmd7z_RangeEnc_ShiftLow(param_1);
            if ((uint)param_1[0xd] >> 0x18 == 0) {
              *(uint *)(param_1 + 0xd) = (uint)param_1[0xd] << 8;
              _Ppmd7z_RangeEnc_ShiftLow(param_1);
            }
          }
          _Ppmd7_Update2(param_1);
          goto LAB_100016f1c;
        }
        uVar8 = uVar8 * pbVar13[1];
        *(uint *)(param_1 + 0xd) = uVar8;
        if (uVar8 >> 0x18 == 0) {
          *(uint *)(param_1 + 0xd) = uVar8 * 0x100;
          _Ppmd7z_RangeEnc_ShiftLow(param_1);
          if ((uint)param_1[0xd] >> 0x18 == 0) {
            *(uint *)(param_1 + 0xd) = (uint)param_1[0xd] << 8;
            _Ppmd7z_RangeEnc_ShiftLow(param_1);
          }
        }
        param_1[2] = (ulong)pbVar13;
        _Ppmd7_Update1_0(param_1);
      }
LAB_100016f1c:
      param_2 = param_2 + 1;
    } while (param_2 != param_3);
  }
  if (*(long *)PTR____stack_chk_guard_100180c30 != local_70) {
                    /* WARNING: Subroutine does not return */
    ___stack_chk_fail();
  }
  return;
code_r0x000100016d2c:
  iVar12 = iVar12 + (uint)(local_170[(uint)*pbVar13] & bVar3);
  pbVar13 = pbVar13 + 6;
  uVar11 = (ulong)((uint)uVar11 ^ 1);
  uVar10 = (ulong)(uVar8 - 1);
  if (uVar8 - 1 == 0) goto code_r0x000100016d4c;
  goto LAB_100016d1c;
code_r0x000100016d4c:
  uVar14 = iVar12 + uVar15;
  *(short *)puVar17 = (short)*puVar17 + (short)uVar14;
  uVar8 = 0;
  if (uVar14 != 0) {
    uVar8 = (uint)param_1[0xd] / uVar14;
  }
  param_1[0xe] = param_1[0xe] + (ulong)(uVar8 * iVar12);
  uVar8 = uVar8 * uVar15;
  *(uint *)(param_1 + 0xd) = uVar8;
  pbVar13 = (byte *)(uVar9 + *(uint *)(puVar22 + 2));
  local_170[*pbVar18] = 0;
  do {
    bVar3 = pbVar13[6];
    local_170[*pbVar13] = 0;
    local_170[bVar3] = 0;
    pbVar13 = pbVar13 + 0xc;
  } while (pbVar13 < pbVar18);
  goto LAB_100016c08;
}

