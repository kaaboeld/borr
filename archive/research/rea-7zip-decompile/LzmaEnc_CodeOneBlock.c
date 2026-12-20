function _LzmaEnc_CodeOneBlock @ 10000edd0
requested LzmaEnc_CodeOneBlock


void _LzmaEnc_CodeOneBlock(undefined8 *param_1,uint param_2,uint param_3)

{
  short sVar1;
  undefined8 *puVar2;
  uint uVar3;
  undefined2 *puVar4;
  int *piVar5;
  uint *puVar6;
  uint uVar7;
  uint uVar8;
  uint uVar9;
  byte bVar10;
  byte bVar11;
  ushort uVar12;
  uint uVar13;
  undefined8 uVar14;
  undefined8 uVar15;
  bool bVar16;
  uint uVar17;
  uint uVar18;
  int iVar19;
  uint uVar20;
  int iVar21;
  int iVar22;
  int iVar23;
  ulong uVar24;
  long lVar25;
  char *pcVar26;
  long lVar27;
  ulong uVar28;
  byte *pbVar29;
  int iVar30;
  undefined4 uVar31;
  uint uVar32;
  int iVar33;
  ulong uVar34;
  byte *pbVar35;
  undefined4 uVar36;
  uint uVar37;
  undefined *puVar38;
  undefined8 *puVar39;
  uint *puVar40;
  byte *pbVar41;
  ulong uVar42;
  uint uVar43;
  uint uVar44;
  long lVar45;
  char *pcVar46;
  uint uVar47;
  uint uVar48;
  uint uVar49;
  ulong uVar50;
  int iVar51;
  uint uVar52;
  uint *puVar53;
  ulong uVar54;
  uint uVar55;
  ulong uVar56;
  uint uVar57;
  uint uVar58;
  uint uVar59;
  ulong uVar60;
  ulong uVar61;
  byte *pbVar62;
  ulong uVar63;
  uint local_214;
  uint local_210;
  uint uStack_20c;
  ulong local_1d0;
  ulong local_188;
  uint local_a4;
  uint local_a0 [4];
  uint local_90 [4];
  long local_80;
  
  local_80 = *(long *)PTR____stack_chk_guard_100180c30;
  if (*(int *)((long)param_1 + 0xdc) == 0) {
LAB_10000ee38:
    if (*(int *)((long)param_1 + 0xd4) == 0) {
      uVar24 = _CheckErrors(param_1);
      if ((int)uVar24 == 0) {
        uVar34 = param_1[0x1c];
        uVar61 = uVar34;
        if (uVar34 == 0) {
          uVar24 = (*(code *)param_1[2])(*param_1);
          if ((int)uVar24 == 0) {
            if (*(long *)PTR____stack_chk_guard_100180c30 == local_80) goto LAB_1000111b0;
            goto LAB_100011244;
          }
          _ReadMatchDistances(param_1,local_90);
          puVar53 = (uint *)(param_1 + 0xe);
          uVar12 = *(ushort *)(param_1 + 0x470);
          uVar47 = (*puVar53 >> 0xb) * (uint)uVar12;
          *(ushort *)(param_1 + 0x470) = uVar12 + (short)(0x800 - uVar12 >> 5);
          if (uVar47 >> 0x18 == 0) {
            uVar47 = uVar47 * 0x100;
            _RangeEnc_ShiftLow(puVar53);
          }
          *(uint *)(param_1 + 0xe) = uVar47;
          lVar25 = (*(code *)param_1[3])(*param_1);
          _LitEnc_Encode(puVar53,param_1[0xd],
                         *(undefined1 *)(lVar25 - (ulong)*(uint *)((long)param_1 + 0x4c)));
          *(int *)((long)param_1 + 0x4c) = *(int *)((long)param_1 + 0x4c) + -1;
          uVar61 = 1;
        }
        uVar24 = (*(code *)param_1[2])(*param_1);
        uVar15 = DAT_1001448f0;
        uVar14 = DAT_1001448e8;
        iVar30 = (int)uVar34;
        uVar34 = uVar61;
        if ((int)uVar24 == 0) {
LAB_10001117c:
          param_1[0x1c] = param_1[0x1c] + (ulong)(uint)((int)uVar34 - iVar30);
          if (*(long *)PTR____stack_chk_guard_100180c30 == local_80) {
LAB_1000111b0:
            _Flush(param_1,uVar34);
            return;
          }
        }
        else {
          puVar4 = (undefined2 *)((long)param_1 + 0xb98c);
          puVar53 = (uint *)(param_1 + 10);
          puVar2 = param_1 + 0x186;
LAB_10000f090:
          do {
            do {
              uVar47 = (uint)uVar61;
              if (*(int *)((long)param_1 + 0xcc) == 0) {
                uVar17 = *(uint *)(param_1 + 6);
                if (*(uint *)((long)param_1 + 0x34) == uVar17) {
                  param_1[6] = 0;
                  if (*(int *)((long)param_1 + 0x4c) == 0) {
                    uVar17 = _ReadMatchDistances(param_1,&local_a4);
                  }
                  else {
                    uVar17 = *(uint *)(param_1 + 7);
                    local_a4 = *(uint *)((long)param_1 + 0x3c);
                  }
                  uVar48 = *(uint *)(param_1 + 8);
                  if (uVar48 < 2) {
                    *(undefined4 *)(param_1 + 0x17) = 0xffffffff;
                    goto LAB_10000f284;
                  }
                  pcVar26 = (char *)(*(code *)param_1[3])(*param_1);
                  lVar25 = 0;
                  uVar24 = 0;
                  pbVar35 = (byte *)(pcVar26 + -1);
                  bVar11 = *pbVar35;
                  uVar18 = uVar48;
                  if (uVar48 < 4) {
                    uVar18 = 3;
                  }
                  if (0x110 < uVar18) {
                    uVar18 = 0x111;
                  }
                  do {
                    uVar32 = puVar53[lVar25];
                    local_90[lVar25] = uVar32;
                    uVar20 = local_90[0];
                    if (((uint)bVar11 == (uint)pbVar35[-(ulong)uVar32]) &&
                       (lVar45 = -(ulong)uVar32, *pcVar26 == pcVar26[lVar45])) {
                      uVar32 = 2;
                      if (uVar48 == 2) {
                        local_a0[lVar25] = 2;
                        uVar32 = (uint)lVar25;
                        if (1 < local_a0[uVar24]) {
                          uVar32 = (uint)uVar24;
                        }
                        uVar24 = (ulong)uVar32;
                      }
                      else {
                        lVar27 = (ulong)uVar18 - 2;
                        pcVar46 = pcVar26;
                        do {
                          pcVar46 = pcVar46 + 1;
                          if (*pcVar46 != pcVar46[lVar45]) goto LAB_10000f358;
                          uVar32 = uVar32 + 1;
                          lVar27 = lVar27 + -1;
                        } while (lVar27 != 0);
                        uVar32 = uVar18;
LAB_10000f358:
                        local_a0[lVar25] = uVar32;
                        uVar57 = (uint)lVar25;
                        if (uVar32 <= local_a0[uVar24]) {
                          uVar57 = (uint)uVar24;
                        }
                        uVar24 = (ulong)uVar57;
                        if (uVar32 == 0x111) break;
                      }
                    }
                    else {
                      local_a0[lVar25] = 0;
                    }
                    lVar25 = lVar25 + 1;
                  } while (lVar25 != 4);
                  uVar48 = local_a0[uVar24];
                  if (uVar48 < *(uint *)(param_1 + 9)) {
                    if (uVar17 < *(uint *)(param_1 + 9)) {
                      local_1d0 = (ulong)local_90[0];
                      bVar10 = pbVar35[-local_1d0];
                      if (uVar48 <= uVar17) {
                        uVar48 = uVar17;
                      }
                      uVar24 = (ulong)uVar48;
                      if (uVar48 < 2 && (uint)bVar11 != (uint)bVar10) {
                        *(undefined4 *)(param_1 + 0x17) = 0xffffffff;
                        uVar48 = 1;
                      }
                      else {
                        uVar18 = *(uint *)((long)param_1 + 0x44);
                        uVar54 = (ulong)uVar18;
                        *puVar4 = (short)uVar18;
                        uVar34 = (ulong)(*(uint *)((long)param_1 + 100) & uVar47);
                        lVar25 = param_1[0xd] +
                                 (ulong)(((((uint)(byte)pcVar26[-2] | uVar47 << 8) &
                                          *(uint *)(param_1 + 0xc)) <<
                                         (ulong)(*(uint *)((long)param_1 + 0xbc) & 0x1f)) * 3) * 2;
                        lVar45 = uVar54 * 0x20 + 0x2380;
                        iVar51 = *(int *)((long)puVar2 +
                                         (ulong)(*(ushort *)((long)param_1 + uVar34 * 2 + lVar45) >>
                                                4) * 4);
                        if (uVar18 < 7) {
                          iVar19 = 0;
                          uVar18 = bVar11 | 0x100;
                          do {
                            uVar50 = 0;
                            if ((uVar18 & 1) != 0) {
                              uVar50 = 0x7f0;
                            }
                            iVar19 = *(int *)((long)puVar2 +
                                             ((uVar50 ^ *(ushort *)
                                                         (lVar25 + (ulong)((uVar18 >> 1) << 1))) >>
                                             4) * 4) + iVar19;
                            bVar16 = 3 < uVar18;
                            uVar18 = uVar18 >> 1;
                          } while (bVar16);
                        }
                        else {
                          iVar19 = _LitEnc_Matched_GetPrice(lVar25,bVar11,bVar10);
                        }
                        uVar18 = iVar19 + iVar51;
                        *(uint *)(param_1 + 0x1735) = uVar18;
                        *(undefined4 *)((long)param_1 + 0xb9b4) = 0xffffffff;
                        *(undefined2 *)((long)param_1 + 0xb9ae) = 0;
                        iVar19 = *(int *)((long)puVar2 +
                                         ((ulong)(*(ushort *)((long)param_1 + uVar34 * 2 + lVar45)
                                                 >> 2) & 0x3ffc ^ 0x1fc));
                        iVar51 = *(int *)((long)puVar2 +
                                         ((ulong)(*(ushort *)((long)param_1 + uVar54 * 2 + 0x2320)
                                                 >> 2) & 0x3ffc ^ 0x1fc)) + iVar19;
                        lVar25 = uVar54 * 0x20 + 0x2500;
                        if (((uint)bVar11 == (uint)bVar10) && (local_a0[0] == 0)) {
                          uVar32 = *(int *)((long)puVar2 +
                                           (ulong)(*(ushort *)((long)param_1 + uVar54 * 2 + 0x2338)
                                                  >> 4) * 4) +
                                   *(int *)((long)puVar2 +
                                           (ulong)(*(ushort *)((long)param_1 + uVar34 * 2 + lVar25)
                                                  >> 4) * 4) + iVar51;
                          if (uVar32 < uVar18) {
                            uVar36 = 0;
                            *(uint *)(param_1 + 0x1735) = uVar32;
                            *(undefined4 *)((long)param_1 + 0xb9b4) = 0;
                            *(undefined2 *)((long)param_1 + 0xb9ae) = 0;
                          }
                          else {
                            uVar36 = 0xffffffff;
                          }
                          if (uVar48 < 2) {
                            *(undefined4 *)(param_1 + 0x17) = uVar36;
                            goto LAB_10000f284;
                          }
                        }
                        lVar45 = 0;
                        *(undefined4 *)(param_1 + 0x1736) = 1;
                        *(uint *)(param_1 + 0x1733) = uVar20;
                        *(uint *)((long)param_1 + 0xb99c) = local_90[1];
                        local_210 = local_90[2];
                        uStack_20c = local_90[1];
                        *(uint *)(param_1 + 0x1734) = local_90[2];
                        *(uint *)((long)param_1 + 0xb9a4) = local_90[3];
                        local_214 = local_90[3];
                        do {
                          uVar18 = local_a0[lVar45];
                          if (1 < uVar18) {
                            uVar12 = *(ushort *)((long)param_1 + uVar54 * 2 + 0x2338) >> 4;
                            if (lVar45 == 0) {
                              iVar23 = *(int *)((long)puVar2 + (ulong)uVar12 * 4);
                              iVar21 = *(int *)((long)puVar2 +
                                               ((ulong)(*(ushort *)
                                                         ((long)param_1 + uVar34 * 2 + lVar25) >> 2)
                                                & 0x3ffc ^ 0x1fc));
LAB_100010084:
                              iVar21 = iVar21 + iVar23;
                            }
                            else {
                              iVar23 = *(int *)((long)puVar2 + (ulong)(uVar12 ^ 0x7f) * 4);
                              uVar12 = *(ushort *)((long)param_1 + uVar54 * 2 + 0x2350) >> 4;
                              if (lVar45 == 1) {
                                iVar21 = *(int *)((long)puVar2 + (ulong)uVar12 * 4);
                                goto LAB_100010084;
                              }
                              iVar21 = *(int *)((long)puVar2 + (ulong)(uVar12 ^ 0x7f) * 4) + iVar23
                                       + *(int *)((long)puVar2 +
                                                 (((ulong)(2 - (uint)lVar45) & 0x7f0 ^
                                                  (ulong)*(ushort *)
                                                          ((long)param_1 + uVar54 * 2 + 0x2368)) >>
                                                 4) * 4);
                            }
                            do {
                              puVar40 = (uint *)(param_1 + (ulong)uVar18 * 4 + 0x1731);
                              uVar32 = iVar21 + iVar51 +
                                       *(int *)((long)param_1 +
                                               (ulong)uVar18 * 4 + uVar34 * 0x440 + 0x7580);
                              if (uVar32 < *puVar40) {
                                *puVar40 = uVar32;
                                puVar40[2] = uVar18;
                                puVar40[3] = (uint)lVar45;
                                *(undefined2 *)((long)puVar40 + 6) = 0;
                              }
                              uVar18 = uVar18 - 1;
                            } while (1 < uVar18);
                          }
                          lVar45 = lVar45 + 1;
                        } while (lVar45 != 4);
                        uVar18 = local_a0[0] + 1;
                        if (uVar18 <= uVar17) {
                          if (uVar18 < 2) {
                            uVar17 = 0;
                            uVar18 = 2;
                          }
                          else {
                            uVar17 = 0xfffffffe;
                            do {
                              uVar17 = uVar17 + 2;
                            } while (*(uint *)((long)param_1 + (ulong)uVar17 * 4 + 0xe30) < uVar18);
                          }
                          iVar51 = *(int *)((long)puVar2 +
                                           (ulong)(*(ushort *)((long)param_1 + uVar54 * 2 + 0x2320)
                                                  >> 4) * 4);
                          while( true ) {
                            puVar40 = (uint *)((long)param_1 + (ulong)uVar17 * 4 + 0xe30);
                            uVar20 = puVar40[1];
                            iVar21 = iVar51 + iVar19 +
                                     *(int *)((long)param_1 +
                                             (ulong)uVar18 * 4 + uVar34 * 0x440 + 0x317c);
                            uVar32 = uVar18;
                            if (4 < uVar18) {
                              uVar32 = 5;
                            }
                            if (uVar20 < 0x80) {
                              uVar32 = *(int *)((long)param_1 +
                                               (ulong)uVar20 * 4 +
                                               (ulong)(uVar32 - 2) * 0x200 + 0x1b00) + iVar21;
                            }
                            else {
                              uVar57 = 0x1e - (int)LZCOUNT(uVar20);
                              uVar32 = *(int *)((long)param_1 + ((ulong)uVar20 & 0xf) * 4 + 0x16c0)
                                       + iVar21 +
                                       *(int *)((long)param_1 +
                                               (ulong)((uVar20 >> (ulong)(uVar57 & 0x1f)) +
                                                      uVar57 * 2) * 4 +
                                               (ulong)(uVar32 - 2) * 0x100 + 0x1700);
                            }
                            puVar6 = (uint *)(param_1 + (ulong)uVar18 * 4 + 0x1731);
                            if (uVar32 < *puVar6) {
                              *puVar6 = uVar32;
                              puVar6[2] = uVar18;
                              puVar6[3] = uVar20 + 4;
                              *(undefined2 *)((long)puVar6 + 6) = 0;
                            }
                            uVar32 = *puVar40;
                            if ((uVar18 == uVar32) && (uVar17 + 2 == local_a4)) break;
                            if (uVar18 == uVar32) {
                              uVar17 = uVar17 + 2;
                            }
                            uVar18 = uVar18 + 1;
                          }
                        }
                        if (uVar48 == 1) {
                          uVar24 = 1;
                          uVar50 = 1;
                        }
                        else {
                          uVar48 = 0x7fe;
                          uVar34 = 1;
                          local_188 = uVar61 & 0xffffffff;
                          uVar54 = uVar61;
                          uVar17 = 0;
                          do {
                            uVar32 = (uint)uVar54;
                            uVar18 = (uint)uVar24;
                            uVar50 = uVar34;
                            if (0x7be < uVar17) {
                              uVar17 = uVar17 + 2;
                              uVar47 = uVar32;
                              if (uVar17 <= uVar18) {
                                uVar47 = *(uint *)(param_1 + (uVar34 & 0xffffffff) * 4 + 0x1731);
                                uVar61 = uVar34;
                                do {
                                  uVar48 = (uint)uVar61;
                                  if (*(uint *)(param_1 + (ulong)uVar17 * 4 + 0x1731) <= uVar47) {
                                    uVar48 = uVar17;
                                    uVar47 = *(uint *)(param_1 + (ulong)uVar17 * 4 + 0x1731);
                                  }
                                  uVar61 = (ulong)uVar48;
                                  uVar17 = uVar17 + 1;
                                } while (uVar17 <= uVar18);
                                iVar51 = uVar48 - (int)uVar34;
                                uVar47 = uVar32;
                                if (iVar51 != 0) {
                                  *(int *)((long)param_1 + 0x4c) =
                                       *(int *)((long)param_1 + 0x4c) + iVar51;
                                  (*(code *)param_1[5])(*param_1);
                                  uVar50 = uVar61;
                                }
                              }
                              break;
                            }
                            uVar20 = _ReadMatchDistances(param_1,&local_a4);
                            if (*(uint *)(param_1 + 9) <= uVar20) {
                              *(uint *)(param_1 + 7) = uVar20;
                              *(uint *)((long)param_1 + 0x3c) = local_a4;
                              uVar47 = uVar32;
                              break;
                            }
                            piVar5 = (int *)(param_1 + uVar34 * 4 + 0x1731);
                            uVar32 = uVar17 + 1;
                            uVar57 = uVar32 - piVar5[2];
                            uVar54 = (ulong)uVar57;
                            if (piVar5[2] == 1) {
                              if (piVar5[3] == 0) {
                                puVar38 = &_kShortRepNextStates;
                              }
                              else {
                                puVar38 = &_kLiteralNextStates;
                              }
                              uVar52 = (uint)(byte)puVar38[(ushort)puVar4[uVar54 * 0x10]];
                            }
                            else {
                              uVar13 = piVar5[3];
                              uVar12 = *(ushort *)((long)piVar5 + 6);
                              if (uVar12 == 0) {
                                puVar39 = param_1 + uVar54 * 4 + 0x1731;
                                puVar40 = (uint *)(puVar39 + 2);
                                uStack_20c = *puVar40;
                                if (uVar13 < 4) {
                                  uVar52 = (uint)(byte)(&_kRepNextStates)
                                                       [(ushort)puVar4[uVar54 * 0x10]];
                                  goto LAB_100010250;
                                }
                                uVar52 = (uint)(byte)(&_kMatchNextStates)
                                                     [(ushort)puVar4[uVar54 * 0x10]];
                              }
                              else {
                                uVar52 = 7;
                                if (uVar13 < 4) {
                                  uVar52 = 8;
                                }
                                if (uVar12 != 1) {
                                  uVar52 = 8;
                                }
                                puVar39 = param_1 + (ulong)(uVar57 - uVar12) * 4 + 0x1731;
                                puVar40 = (uint *)(puVar39 + 2);
                                uStack_20c = *puVar40;
                                if (uVar13 < 4) {
LAB_100010250:
                                  local_1d0 = (ulong)uStack_20c;
                                  if (uVar13 == 0) {
                                    local_90[1] = *(uint *)((long)puVar39 + 0x14);
                                    local_210 = *(uint *)(puVar39 + 3);
                                    local_214 = *(uint *)((long)puVar39 + 0x1c);
                                    local_90[0] = uStack_20c;
                                    local_90[2] = local_210;
                                    local_90[3] = local_214;
                                    uStack_20c = local_90[1];
                                  }
                                  else {
                                    local_90[2] = *(uint *)((long)puVar39 + 0x14);
                                    local_1d0 = (ulong)local_90[2];
                                    local_90[1] = uStack_20c;
                                    if (uVar13 == 1) {
                                      local_214 = *(uint *)((long)puVar39 + 0x1c);
                                      local_210 = *(uint *)(puVar39 + 3);
                                      local_90[0] = local_90[2];
                                      local_90[2] = *(uint *)(puVar39 + 3);
                                      local_90[3] = local_214;
                                    }
                                    else {
                                      local_1d0 = (ulong)puVar40[uVar13];
                                      local_214 = puVar40[(ulong)uVar13 ^ 1];
                                      local_210 = local_90[2];
                                      local_90[0] = puVar40[uVar13];
                                      local_90[3] = local_214;
                                    }
                                  }
                                  goto LAB_1000102d8;
                                }
                              }
                              local_1d0 = (ulong)(uVar13 - 3);
                              local_214 = *(uint *)(puVar39 + 3);
                              local_210 = *(uint *)((long)puVar39 + 0x14);
                              local_90[0] = uVar13 - 3;
                              local_90[1] = uStack_20c;
                              local_90[2] = *(uint *)((long)puVar39 + 0x14);
                              local_90[3] = local_214;
                            }
LAB_1000102d8:
                            uVar57 = (int)local_188 + 1;
                            *(short *)(piVar5 + 1) = (short)uVar52;
                            piVar5[4] = (int)local_1d0;
                            piVar5[5] = uStack_20c;
                            piVar5[6] = local_210;
                            piVar5[7] = local_214;
                            pbVar35 = (byte *)(*(code *)param_1[3])(*param_1);
                            bVar16 = false;
                            pbVar29 = pbVar35 + -1;
                            bVar11 = *pbVar29;
                            pbVar62 = pbVar29 + -local_1d0;
                            bVar10 = *pbVar62;
                            uVar13 = *(uint *)((long)param_1 + 100);
                            uVar60 = (ulong)(uVar13 & uVar57);
                            uVar54 = (ulong)uVar52;
                            iVar19 = *piVar5;
                            uVar50 = (ulong)(*(ushort *)
                                              ((long)param_1 + uVar60 * 2 + uVar54 * 0x20 + 0x2380)
                                            >> 2) & 0x3ffc;
                            iVar51 = *(int *)((long)puVar2 + (uVar50 ^ 0x1fc));
                            uVar34 = uVar34 + 1;
                            puVar40 = (uint *)(param_1 + uVar34 * 4 + 0x1731);
                            uVar49 = *puVar40;
                            if ((bVar10 == bVar11 && uVar49 >> 0x1e == 0) ||
                               (uVar43 = *(int *)((long)puVar2 + uVar50) + iVar19, uVar49 < uVar43))
                            {
                              uVar43 = 0;
                            }
                            else {
                              lVar25 = param_1[0xd] +
                                       (ulong)(((((uint)pbVar35[-2] | uVar57 * 0x100) &
                                                *(uint *)(param_1 + 0xc)) <<
                                               (ulong)(*(uint *)((long)param_1 + 0xbc) & 0x1f)) * 3)
                                       * 2;
                              if (uVar52 < 7) {
                                iVar21 = 0;
                                uVar37 = bVar11 | 0x100;
                                do {
                                  uVar50 = 0;
                                  if ((uVar37 & 1) != 0) {
                                    uVar50 = 0x7f0;
                                  }
                                  iVar21 = *(int *)((long)puVar2 +
                                                   ((uVar50 ^ *(ushort *)
                                                               (lVar25 + (ulong)((uVar37 >> 1) << 1)
                                                               )) >> 4) * 4) + iVar21;
                                  bVar16 = 3 < uVar37;
                                  uVar37 = uVar37 >> 1;
                                } while (bVar16);
                              }
                              else {
                                iVar21 = _LitEnc_Matched_GetPrice(lVar25,bVar11,bVar10,puVar2);
                              }
                              uVar43 = iVar21 + uVar43;
                              bVar16 = uVar43 < uVar49;
                              if (bVar16) {
                                *puVar40 = uVar43;
                                *(undefined8 *)(puVar40 + 2) = uVar14;
                                *(undefined2 *)((long)puVar40 + 6) = 0;
                                uVar49 = uVar43;
                              }
                            }
                            iVar51 = iVar51 + iVar19;
                            uVar37 = *(int *)((long)puVar2 +
                                             ((ulong)(*(ushort *)
                                                       ((long)param_1 + uVar54 * 2 + 0x2320) >> 2) &
                                              0x3ffc ^ 0x1fc)) + iVar51;
                            uVar9 = *(uint *)(param_1 + 8);
                            uVar50 = (ulong)uVar9;
                            uVar8 = uVar9;
                            if (0x7fe - uVar17 <= uVar9) {
                              uVar8 = 0x7fe - uVar17;
                            }
                            if (((((uVar52 < 7) && (bVar10 == bVar11)) && (uVar37 < uVar49)) &&
                                ((puVar40[2] < 2 || (puVar40[3] != 0)))) &&
                               (uVar52 = *(int *)((long)puVar2 +
                                                 (ulong)(*(ushort *)
                                                          ((long)param_1 + uVar54 * 2 + 0x2338) >> 4
                                                        ) * 4) +
                                         *(int *)((long)puVar2 +
                                                 (ulong)(*(ushort *)
                                                          ((long)param_1 +
                                                          uVar60 * 2 + uVar54 * 0x20 + 0x2500) >> 4)
                                                 * 4) + uVar37, uVar52 < uVar49)) {
                              bVar16 = false;
                              *puVar40 = uVar52;
                              *(undefined8 *)(puVar40 + 2) = uVar15;
                              *(undefined2 *)((long)puVar40 + 6) = 0;
                            }
                            uVar28 = (ulong)uVar48;
                            if (1 < uVar8) {
                              uVar49 = *(uint *)(param_1 + 9);
                              uVar52 = uVar8;
                              if (uVar49 <= uVar8) {
                                uVar52 = uVar49;
                              }
                              if (((((uVar43 != 0 && !bVar16) && bVar10 != bVar11) && uVar8 != 2) &&
                                  (*pbVar35 == pbVar62[1])) && (pbVar35[1] == pbVar62[2])) {
                                uVar59 = uVar49 + 1;
                                uVar55 = uVar8;
                                if (uVar59 < uVar8) {
                                  uVar55 = uVar49 + 1;
                                }
                                if (uVar55 < 4) {
                                  uVar55 = 3;
                                }
                                else {
                                  uVar24 = uVar50;
                                  if (uVar28 <= uVar50) {
                                    uVar24 = uVar28;
                                  }
                                  if (uVar59 <= uVar24) {
                                    uVar24 = (ulong)uVar59;
                                  }
                                  pbVar62 = pbVar35 + 2;
                                  lVar25 = -3;
                                  do {
                                    if (*pbVar62 != pbVar62[-local_1d0]) {
                                      uVar55 = -(int)lVar25;
                                      break;
                                    }
                                    pbVar62 = pbVar62 + 1;
                                    lVar25 = lVar25 + -1;
                                  } while (-lVar25 != uVar24);
                                }
                                uVar42 = (ulong)(byte)(&_kLiteralNextStates)[uVar54];
                                uVar44 = uVar13 & (int)local_188 + 2U;
                                uVar59 = uVar55 + uVar32;
                                if (uVar18 <= uVar59) {
                                  uVar18 = uVar59;
                                }
                                uVar24 = (ulong)uVar18;
                                uVar18 = *(int *)((long)puVar2 +
                                                 ((ulong)(*(ushort *)
                                                           ((long)param_1 +
                                                           (ulong)uVar44 * 2 +
                                                           uVar42 * 0x20 + 0x2380) >> 2) & 0x3ffc ^
                                                 0x1fc)) + uVar43 +
                                         *(int *)((long)puVar2 +
                                                 ((ulong)(*(ushort *)
                                                           ((long)param_1 +
                                                           (ulong)uVar44 * 2 +
                                                           uVar42 * 0x20 + 0x2500) >> 2) & 0x3ffc ^
                                                 0x1fc)) +
                                         *(int *)((long)puVar2 +
                                                 ((ulong)(*(ushort *)
                                                           ((long)param_1 + uVar42 * 2 + 0x2320) >>
                                                         2) & 0x3ffc ^ 0x1fc)) +
                                         *(int *)((long)puVar2 +
                                                 (ulong)(*(ushort *)
                                                          ((long)param_1 + uVar42 * 2 + 0x2338) >> 4
                                                        ) * 4) +
                                         *(int *)((long)param_1 +
                                                 (ulong)(uVar55 - 1) * 4 + (ulong)uVar44 * 0x440 +
                                                 0x7580);
                                puVar40 = (uint *)(param_1 + (ulong)uVar59 * 4 + 0x1731);
                                if (uVar18 < *puVar40) {
                                  *puVar40 = uVar18;
                                  puVar40[2] = uVar55 - 1;
                                  puVar40[3] = 0;
                                  *(undefined2 *)((long)puVar40 + 6) = 1;
                                }
                              }
                              lVar25 = 0;
                              uVar42 = uVar50;
                              if (uVar49 <= uVar50) {
                                uVar42 = (ulong)uVar49;
                              }
                              if (uVar28 <= uVar42) {
                                uVar42 = uVar28;
                              }
                              uVar18 = 2;
                              do {
                                pbVar62 = pbVar29 + -(ulong)local_90[lVar25];
                                if ((*pbVar29 == *pbVar62) && (*pbVar35 == pbVar62[1])) {
                                  if (uVar52 < 3) {
                                    uVar43 = 2;
                                  }
                                  else {
                                    lVar45 = -2;
                                    pbVar41 = pbVar35;
                                    do {
                                      pbVar41 = pbVar41 + 1;
                                      if (*pbVar41 != pbVar41[-(ulong)local_90[lVar25]]) {
                                        uVar43 = -(int)lVar45;
                                        goto LAB_1000106a0;
                                      }
                                      lVar45 = lVar45 + -1;
                                    } while (-uVar42 != lVar45);
                                    uVar43 = uVar52;
                                  }
LAB_1000106a0:
                                  uVar59 = (uint)uVar24;
                                  if ((uint)uVar24 <= uVar43 + uVar32) {
                                    uVar59 = uVar43 + uVar32;
                                  }
                                  uVar12 = *(ushort *)((long)param_1 + uVar54 * 2 + 0x2338) >> 4;
                                  uVar55 = (uint)lVar25;
                                  if (lVar25 == 0) {
                                    iVar19 = *(int *)((long)puVar2 +
                                                     ((ulong)(*(ushort *)
                                                               ((long)param_1 +
                                                               uVar60 * 2 + uVar54 * 0x20 + 0x2500)
                                                             >> 2) & 0x3ffc ^ 0x1fc)) +
                                             *(int *)((long)puVar2 + (ulong)uVar12 * 4);
                                  }
                                  else {
                                    iVar19 = *(int *)((long)puVar2 + (ulong)(uVar12 ^ 0x7f) * 4);
                                    uVar12 = *(ushort *)((long)param_1 + uVar54 * 2 + 0x2350) >> 4;
                                    if (lVar25 == 1) {
                                      iVar19 = *(int *)((long)puVar2 + (ulong)uVar12 * 4) + iVar19;
                                    }
                                    else {
                                      iVar19 = *(int *)((long)puVar2 + (ulong)(uVar12 ^ 0x7f) * 4) +
                                               iVar19 + *(int *)((long)puVar2 +
                                                                (((ulong)(2 - uVar55) & 0x7f0 ^
                                                                 (ulong)*(ushort *)
                                                                         ((long)param_1 +
                                                                         uVar54 * 2 + 0x2368)) >> 4)
                                                                * 4);
                                    }
                                  }
                                  uVar44 = uVar43;
                                  do {
                                    puVar40 = (uint *)(param_1 +
                                                      (ulong)(uVar17 + uVar44 + 1) * 4 + 0x1731);
                                    uVar3 = *(int *)((long)param_1 +
                                                    (ulong)uVar44 * 4 + uVar60 * 0x440 + 0x7580) +
                                            iVar19 + uVar37;
                                    if (uVar3 < *puVar40) {
                                      *puVar40 = uVar3;
                                      puVar40[2] = uVar44;
                                      puVar40[3] = uVar55;
                                      *(undefined2 *)((long)puVar40 + 6) = 0;
                                    }
                                    uVar44 = uVar44 - 1;
                                  } while (1 < uVar44);
                                  lVar45 = (ulong)uVar43 + 1;
                                  uVar44 = (uint)lVar45;
                                  if (lVar25 != 0) {
                                    uVar44 = uVar18;
                                  }
                                  uVar18 = (uint)lVar45 + uVar49;
                                  uVar3 = uVar18;
                                  if (uVar8 <= uVar18) {
                                    uVar3 = uVar8;
                                  }
                                  uVar58 = uVar43 + 3;
                                  uVar24 = (ulong)uVar58;
                                  if (((uVar58 <= uVar3) && (pbVar29[lVar45] == pbVar62[lVar45])) &&
                                     (lVar27 = (ulong)uVar43 + 2, pbVar29[lVar27] == pbVar62[lVar27]
                                     )) {
                                    uVar7 = uVar43 + uVar57 & uVar13;
                                    iVar21 = *(int *)((long)param_1 +
                                                     (ulong)uVar43 * 4 + uVar60 * 0x440 + 0x7580);
                                    iVar23 = *(int *)((long)puVar2 +
                                                     (ulong)(*(ushort *)
                                                              ((long)param_1 +
                                                              (ulong)uVar7 * 2 +
                                                              (ulong)(byte)(&_kRepNextStates)
                                                                           [uVar54] * 0x20 + 0x2380)
                                                            >> 4) * 4);
                                    iVar22 = _LitEnc_Matched_GetPrice
                                                       (param_1[0xd] +
                                                        (ulong)(((((uint)(pbVar29 + uVar43)[-1] |
                                                                  (uVar43 + uVar57) * 0x100) &
                                                                 *(uint *)(param_1 + 0xc)) <<
                                                                (ulong)(*(uint *)((long)param_1 +
                                                                                 0xbc) & 0x1f)) * 3)
                                                        * 2,pbVar29[uVar43],pbVar62[uVar43]);
                                    if (uVar58 < uVar3) {
                                      uVar58 = uVar9;
                                      if (uVar48 <= uVar9) {
                                        uVar58 = uVar48;
                                      }
                                      if (uVar18 <= uVar58) {
                                        uVar58 = uVar18;
                                      }
                                      iVar33 = (uVar58 - uVar43) + -3;
                                      do {
                                        if (pbVar29[uVar24] != pbVar62[uVar24]) goto LAB_1000108cc;
                                        uVar24 = uVar24 + 1;
                                        iVar33 = iVar33 + -1;
                                      } while (iVar33 != 0);
                                      uVar24 = (ulong)uVar3;
LAB_1000108cc:
                                      uVar58 = (uint)uVar24;
                                    }
                                    uVar3 = uVar7 + 1 & uVar13;
                                    uVar18 = uVar58 + uVar32;
                                    if (uVar59 <= uVar18) {
                                      uVar59 = uVar18;
                                    }
                                    puVar40 = (uint *)(param_1 + (ulong)uVar18 * 4 + 0x1731);
                                    uVar18 = iVar21 + iVar19 + uVar37 + iVar23 + iVar22 +
                                             *(int *)((long)puVar2 +
                                                     ((ulong)(*(ushort *)
                                                               ((long)param_1 +
                                                               (ulong)uVar3 * 2 + 0x2420) >> 2) &
                                                      0x3ffc ^ 0x1fc)) +
                                             *(int *)((long)puVar2 +
                                                     ((ulong)(*(ushort *)
                                                               ((long)param_1 +
                                                               (ulong)uVar3 * 2 + 0x25a0) >> 2) &
                                                      0x3ffc ^ 0x1fc)) +
                                             *(int *)((long)puVar2 +
                                                     ((ulong)(*(ushort *)((long)param_1 + 0x232a) >>
                                                             2) & 0x3ffc ^ 0x1fc)) +
                                             *(int *)((long)puVar2 +
                                                     (ulong)(*(ushort *)((long)param_1 + 0x2342) >>
                                                            4) * 4) +
                                             *(int *)((long)param_1 +
                                                     (ulong)(uVar58 + ~uVar43) * 4 +
                                                     (ulong)uVar3 * 0x440 + 0x7580);
                                    if (uVar18 < *puVar40) {
                                      *puVar40 = uVar18;
                                      *(short *)((long)puVar40 + 6) = (short)lVar45;
                                      puVar40[2] = uVar58 + ~uVar43;
                                      puVar40[3] = uVar55;
                                    }
                                  }
                                  uVar24 = (ulong)uVar59;
                                  uVar18 = uVar44;
                                }
                                lVar25 = lVar25 + 1;
                              } while (lVar25 != 4);
                              if (uVar52 < uVar20) {
                                uVar42 = 0;
                                do {
                                  uVar56 = uVar42;
                                  local_a4 = (int)uVar56 + 2;
                                  uVar42 = (ulong)local_a4;
                                } while (*(uint *)((long)param_1 + uVar56 * 4 + 0xe30) < uVar52);
                                *(uint *)((long)param_1 + uVar56 * 4 + 0xe30) = uVar52;
                                uVar20 = uVar52;
                              }
                              uVar17 = local_a4;
                              if (uVar18 <= uVar20) {
                                iVar19 = *(int *)((long)puVar2 +
                                                 (ulong)(*(ushort *)
                                                          ((long)param_1 + uVar54 * 2 + 0x2320) >> 4
                                                        ) * 4);
                                uVar52 = 0xfffffffe;
                                do {
                                  uVar52 = uVar52 + 2;
                                } while (*(uint *)((long)param_1 + (ulong)uVar52 * 4 + 0xe30) <
                                         uVar18);
                                uVar37 = *(uint *)((long)param_1 + (ulong)uVar52 * 4 + 0xe34);
                                uVar43 = (uint)uVar24;
                                if ((uint)uVar24 <= uVar20 + uVar32) {
                                  uVar43 = uVar20 + uVar32;
                                }
                                uVar24 = (ulong)uVar43;
                                uVar20 = 0x1e - (int)LZCOUNT(uVar37);
                                uVar43 = (uVar37 >> (ulong)(uVar20 & 0x1f)) + uVar20 * 2;
                                uVar20 = uVar18 + 3;
                                uVar59 = uVar49 + uVar18;
                                if (uVar48 <= uVar9) {
                                  uVar9 = uVar48;
                                }
                                do {
                                  uVar59 = uVar59 + 1;
                                  uVar42 = uVar50;
                                  if (uVar28 <= uVar50) {
                                    uVar42 = uVar28;
                                  }
                                  if (uVar59 <= uVar42) {
                                    uVar42 = (ulong)uVar59;
                                  }
                                  uVar55 = uVar9;
                                  if (uVar59 <= uVar9) {
                                    uVar55 = uVar59;
                                  }
                                  uVar44 = uVar18 - 2;
                                  if (2 < uVar44) {
                                    uVar44 = 3;
                                  }
                                  if (uVar37 < 0x80) {
                                    iVar21 = *(int *)((long)param_1 +
                                                     (ulong)uVar37 * 4 +
                                                     (ulong)uVar44 * 0x200 + 0x1b00);
                                  }
                                  else {
                                    iVar21 = *(int *)((long)param_1 +
                                                     (ulong)(uVar37 & 0xf) * 4 + 0x16c0) +
                                             *(int *)((long)param_1 +
                                                     (ulong)uVar43 * 4 +
                                                     (ulong)uVar44 * 0x100 + 0x1700);
                                  }
                                  uVar44 = iVar19 + iVar51 +
                                           *(int *)((long)param_1 +
                                                   (ulong)uVar18 * 4 + uVar60 * 0x440 + 0x317c) +
                                           iVar21;
                                  puVar40 = (uint *)(param_1 + (ulong)(uVar18 + uVar32) * 4 + 0x1731
                                                    );
                                  if (uVar44 < *puVar40) {
                                    *puVar40 = uVar44;
                                    puVar40[2] = uVar18;
                                    puVar40[3] = uVar37 + 4;
                                    *(undefined2 *)((long)puVar40 + 6) = 0;
                                  }
                                  uVar56 = (ulong)uVar20;
                                  if (uVar18 == *(uint *)((long)param_1 + (ulong)uVar52 * 4 + 0xe30)
                                     ) {
                                    uVar43 = uVar18 + 1;
                                    uVar3 = uVar43 + uVar49;
                                    if (uVar8 <= uVar43 + uVar49) {
                                      uVar3 = uVar8;
                                    }
                                    uVar58 = uVar18 + 3;
                                    if (((uVar58 <= uVar3) &&
                                        (lVar25 = -2 - (ulong)uVar37,
                                        pbVar29[uVar43] == pbVar35[(ulong)uVar43 + lVar25])) &&
                                       (pbVar29[uVar18 + 2] == pbVar35[(ulong)(uVar18 + 2) + lVar25]
                                       )) {
                                      uVar63 = (ulong)uVar58;
                                      if (uVar58 < uVar3) {
                                        do {
                                          uVar63 = uVar56;
                                          if (pbVar29[uVar56] != pbVar35[uVar56 + lVar25])
                                          goto LAB_100010be4;
                                          uVar56 = uVar56 + 1;
                                        } while (uVar42 != uVar56);
                                        uVar63 = (ulong)uVar55;
                                      }
LAB_100010be4:
                                      uVar55 = uVar18 + uVar57 & uVar13;
                                      iVar21 = *(int *)((long)puVar2 +
                                                       (ulong)(*(ushort *)
                                                                ((long)param_1 +
                                                                (ulong)uVar55 * 2 +
                                                                (ulong)(byte)(&_kMatchNextStates)
                                                                             [uVar54] * 0x20 +
                                                                0x2380) >> 4) * 4);
                                      iVar23 = _LitEnc_Matched_GetPrice
                                                         (param_1[0xd] +
                                                          (ulong)(((((uint)(pbVar29 + uVar18)[-1] |
                                                                    (uVar18 + uVar57) * 0x100) &
                                                                   *(uint *)(param_1 + 0xc)) <<
                                                                  (ulong)(*(uint *)((long)param_1 +
                                                                                   0xbc) & 0x1f)) *
                                                                 3) * 2,pbVar29[uVar18],
                                                          pbVar35[(ulong)uVar18 + lVar25]);
                                      uVar3 = uVar55 + 1 & uVar13;
                                      uVar55 = (int)uVar63 + uVar32;
                                      uVar58 = (uint)uVar24;
                                      if ((uint)uVar24 <= uVar55) {
                                        uVar58 = uVar55;
                                      }
                                      uVar24 = (ulong)uVar58;
                                      uVar58 = (int)uVar63 + ~uVar18;
                                      puVar40 = (uint *)(param_1 + (ulong)uVar55 * 4 + 0x1731);
                                      uVar55 = iVar21 + uVar44 + iVar23 +
                                                        *(int *)((long)puVar2 +
                                                                ((ulong)(*(ushort *)
                                                                          ((long)param_1 +
                                                                          (ulong)uVar3 * 2 + 0x2400)
                                                                        >> 2) & 0x3ffc ^ 0x1fc)) +
                                               *(int *)((long)puVar2 +
                                                       ((ulong)(*(ushort *)
                                                                 ((long)param_1 +
                                                                 (ulong)uVar3 * 2 + 0x2580) >> 2) &
                                                        0x3ffc ^ 0x1fc)) +
                                               *(int *)((long)puVar2 +
                                                       ((ulong)(*(ushort *)(param_1 + 0x465) >> 2) &
                                                        0x3ffc ^ 0x1fc)) +
                                               *(int *)((long)puVar2 +
                                                       (ulong)(*(ushort *)(param_1 + 0x468) >> 4) *
                                                       4) +
                                               *(int *)((long)param_1 +
                                                       (ulong)uVar58 * 4 + (ulong)uVar3 * 0x440 +
                                                       0x7580);
                                      if (uVar55 < *puVar40) {
                                        *puVar40 = uVar55;
                                        *(short *)((long)puVar40 + 6) = (short)uVar43;
                                        puVar40[2] = uVar58;
                                        puVar40[3] = uVar37 + 4;
                                      }
                                    }
                                    uVar52 = uVar52 + 2;
                                    if (uVar52 == uVar17) break;
                                    uVar37 = *(uint *)((long)param_1 + (ulong)uVar52 * 4 + 0xe34);
                                    uVar43 = 0x1e - (int)LZCOUNT(uVar37);
                                    uVar43 = (uVar37 >> (ulong)(uVar43 & 0x1f)) + uVar43 * 2;
                                  }
                                  uVar18 = uVar18 + 1;
                                  uVar20 = uVar20 + 1;
                                } while( true );
                              }
                            }
                            uVar54 = uVar61 & 0xffffffff;
                            uVar48 = uVar48 - 1;
                            local_188 = (ulong)uVar57;
                            uVar17 = uVar32;
                            uVar50 = uVar24;
                          } while (uVar34 != uVar24);
                        }
                        do {
                          *(undefined4 *)(param_1 + uVar24 * 4 + 0x1731) = 0x40000000;
                          uVar17 = (int)uVar24 - 1;
                          uVar24 = (ulong)uVar17;
                        } while (uVar17 != 0);
                        uVar17 = (int)uVar50 + 1;
                        uVar24 = (ulong)uVar17;
                        *(uint *)((long)param_1 + 0x34) = uVar17;
                        while( true ) {
                          uVar32 = (uint)uVar24;
                          lVar25 = (uVar50 & 0xffffffff) * 0x20;
                          uVar48 = *(uint *)(param_1 + (uVar50 & 0xffffffff) * 4 + 0x1732);
                          uVar36 = *(undefined4 *)((long)param_1 + lVar25 + 0xb994);
                          uVar12 = *(ushort *)((long)param_1 + lVar25 + 0xb98e);
                          uVar18 = (int)uVar50 - uVar48;
                          uVar50 = (ulong)uVar18;
                          uVar17 = uVar32;
                          if (uVar12 != 0) {
                            uVar17 = uVar32 - 1;
                            lVar25 = (ulong)uVar17 * 0x20;
                            *(uint *)(param_1 + (ulong)uVar17 * 4 + 0x1732) = uVar48;
                            uVar50 = (ulong)(uVar18 - uVar12);
                            uVar48 = uVar12 - 1;
                            if (uVar48 == 0) {
                              *(undefined4 *)((long)param_1 + lVar25 + 0xb994) = uVar36;
                              uVar48 = 1;
                              uVar36 = 0xffffffff;
                            }
                            else {
                              *(undefined4 *)((long)param_1 + lVar25 + 0xb994) = 0;
                              uVar17 = uVar32 - 2;
                              param_1[(ulong)uVar17 * 4 + 0x1732] = uVar14;
                            }
                          }
                          if ((int)uVar50 == 0) break;
                          uVar24 = (ulong)(uVar17 - 1);
                          *(uint *)(param_1 + uVar24 * 4 + 0x1732) = uVar48;
                          *(undefined4 *)((long)param_1 + uVar24 * 0x20 + 0xb994) = uVar36;
                        }
                        *(undefined4 *)(param_1 + 0x17) = uVar36;
                        *(uint *)(param_1 + 6) = uVar17;
                      }
                    }
                    else {
                      *(int *)(param_1 + 0x17) =
                           *(int *)((long)param_1 + (ulong)local_a4 * 4 + 0xe2c) + 4;
                      *(uint *)((long)param_1 + 0x4c) =
                           *(int *)((long)param_1 + 0x4c) + (uVar17 - 1);
                      (*(code *)param_1[5])(*param_1);
                      uVar48 = uVar17;
                    }
                  }
                  else {
                    *(int *)(param_1 + 0x17) = (int)uVar24;
                    *(uint *)((long)param_1 + 0x4c) = *(int *)((long)param_1 + 0x4c) + (uVar48 - 1);
                    (*(code *)param_1[5])(*param_1);
                  }
                }
                else {
                  uVar48 = *(uint *)(param_1 + (ulong)uVar17 * 4 + 0x1732);
                  *(undefined4 *)(param_1 + 0x17) =
                       *(undefined4 *)((long)param_1 + (ulong)uVar17 * 0x20 + 0xb994);
                  *(uint *)(param_1 + 6) = uVar17 + 1;
                }
              }
              else {
                if (*(int *)((long)param_1 + 0x4c) == 0) {
                  uVar17 = _ReadMatchDistances(param_1,local_90);
                }
                else {
                  uVar17 = *(uint *)(param_1 + 7);
                  local_90[0] = *(uint *)((long)param_1 + 0x3c);
                }
                uVar18 = *(uint *)(param_1 + 8);
                *(undefined4 *)(param_1 + 0x17) = 0xffffffff;
                if (uVar18 < 2) {
LAB_10000f284:
                  uVar48 = 1;
                }
                else {
                  pcVar26 = (char *)(*(code *)param_1[3])(*param_1);
                  lVar25 = 0;
                  uVar32 = uVar18;
                  if (uVar18 < 4) {
                    uVar32 = 3;
                  }
                  if (0x110 < uVar32) {
                    uVar32 = 0x111;
                  }
                  uVar20 = 0;
                  uVar36 = 0;
                  do {
                    uVar48 = uVar20;
                    uVar31 = uVar36;
                    if ((pcVar26[-1] == (pcVar26 + -1)[-(ulong)puVar53[lVar25]]) &&
                       (lVar45 = -(ulong)puVar53[lVar25], *pcVar26 == pcVar26[lVar45])) {
                      uVar57 = 2;
                      uVar48 = 2;
                      if (uVar18 != 2) {
                        lVar27 = (ulong)uVar32 - 2;
                        pcVar46 = pcVar26;
                        do {
                          pcVar46 = pcVar46 + 1;
                          uVar48 = uVar57;
                          if (*pcVar46 != pcVar46[lVar45]) goto LAB_10000f194;
                          uVar57 = uVar57 + 1;
                          lVar27 = lVar27 + -1;
                        } while (lVar27 != 0);
                        uVar48 = uVar32;
                      }
LAB_10000f194:
                      if (*(uint *)(param_1 + 9) <= uVar48) {
                        *(int *)(param_1 + 0x17) = (int)lVar25;
                        iVar51 = uVar48 - 1;
                        goto LAB_10000f508;
                      }
                      uVar31 = (int)lVar25;
                      if (uVar48 <= uVar20) {
                        uVar31 = uVar36;
                        uVar48 = uVar20;
                      }
                    }
                    lVar25 = lVar25 + 1;
                    uVar20 = uVar48;
                    uVar36 = uVar31;
                  } while (lVar25 != 4);
                  if (uVar17 < *(uint *)(param_1 + 9)) {
                    if (uVar17 < 2) {
                      uVar32 = 0;
                    }
                    else {
                      uVar24 = (ulong)local_90[0];
                      uVar32 = *(uint *)((long)param_1 + uVar24 * 4 + 0xe2c);
                      while (((2 < (uint)uVar24 &&
                              (uVar17 == *(int *)((long)param_1 + uVar24 * 4 + 0xe20) + 1U)) &&
                             (uVar20 = *(uint *)((long)param_1 + uVar24 * 4 + 0xe24),
                             uVar20 < uVar32 >> 7))) {
                        uVar24 = (ulong)((uint)uVar24 - 2);
                        uVar17 = uVar17 - 1;
                        uVar32 = uVar20;
                      }
                      if (0x7f < uVar32 && uVar17 == 2) {
                        uVar17 = 1;
                      }
                    }
                    if ((uVar48 < 2) ||
                       (((uVar48 + 1 < uVar17 && ((uVar48 + 2 < uVar17 || (uVar32 < 0x200)))) &&
                        ((uVar48 + 3 < uVar17 || (uVar32 < 0x8000)))))) {
                      uVar48 = 1;
                      if ((uVar18 != 2) && (1 < uVar17)) {
                        uVar18 = _ReadMatchDistances(param_1,(long)param_1 + 0x3c);
                        *(uint *)(param_1 + 7) = uVar18;
                        if (uVar18 < 2) {
LAB_10000f5b0:
                          pcVar26 = (char *)(*(code *)param_1[3])(*param_1);
                          lVar25 = 0;
                          do {
                            if ((pcVar26[-1] == (pcVar26 + -1)[-(ulong)puVar53[lVar25]]) &&
                               (lVar45 = -(ulong)puVar53[lVar25], *pcVar26 == pcVar26[lVar45])) {
                              lVar27 = (ulong)(uVar17 - 1) - 2;
                              pcVar46 = pcVar26;
                              if (uVar17 - 1 < 3) goto LAB_10000f284;
                              while (pcVar46 = pcVar46 + 1, *pcVar46 == pcVar46[lVar45]) {
                                lVar27 = lVar27 + -1;
                                if (lVar27 == 0) goto LAB_10000f284;
                              }
                            }
                            lVar25 = lVar25 + 1;
                          } while (lVar25 != 4);
                          *(uint *)(param_1 + 0x17) = uVar32 + 4;
                          iVar51 = uVar17 - 2;
                          uVar48 = uVar17;
                          if (iVar51 != 0) goto LAB_10000f508;
                          uVar48 = 2;
                        }
                        else {
                          uVar20 = *(uint *)((long)param_1 +
                                            (ulong)*(uint *)((long)param_1 + 0x3c) * 4 + 0xe2c);
                          if ((uVar18 < uVar17) || (uVar32 <= uVar20)) {
                            if (((uVar18 <= uVar17 + 1) &&
                                (uVar32 < uVar20 >> 7 || uVar18 != uVar17 + 1)) &&
                               (((uVar17 < 3 || (uVar18 + 1 < uVar17)) || (uVar32 >> 7 <= uVar20))))
                            goto LAB_10000f5b0;
                          }
                        }
                      }
                      goto LAB_10000f660;
                    }
                    *(undefined4 *)(param_1 + 0x17) = uVar31;
                    iVar51 = uVar48 - 1;
                  }
                  else {
                    *(int *)(param_1 + 0x17) =
                         *(int *)((long)param_1 + (ulong)local_90[0] * 4 + 0xe2c) + 4;
                    iVar51 = uVar17 - 1;
                    uVar48 = uVar17;
                  }
LAB_10000f508:
                  *(int *)((long)param_1 + 0x4c) = *(int *)((long)param_1 + 0x4c) + iVar51;
                  (*(code *)param_1[5])(*param_1);
                }
              }
LAB_10000f660:
              uVar34 = (ulong)(*(uint *)((long)param_1 + 100) & uVar47);
              uVar24 = (ulong)*(uint *)((long)param_1 + 0x44);
              lVar25 = uVar24 * 0x20 + 0x2380;
              uVar12 = *(ushort *)((long)param_1 + uVar34 * 2 + lVar25);
              uVar18 = (*(uint *)(param_1 + 0xe) >> 0xb) * (uint)uVar12;
              uVar17 = *(uint *)(param_1 + 0x17);
              if (uVar17 == 0xffffffff) {
                *(ushort *)((long)param_1 + uVar34 * 2 + lVar25) =
                     uVar12 + (short)(0x800 - uVar12 >> 5);
                if (uVar18 >> 0x18 == 0) {
                  uVar18 = uVar18 * 0x100;
                  _RangeEnc_ShiftLow(param_1 + 0xe);
                }
                *(uint *)(param_1 + 0xe) = uVar18;
                lVar25 = (*(code *)param_1[3])(*param_1);
                pbVar35 = (byte *)(lVar25 - (ulong)*(uint *)((long)param_1 + 0x4c));
                lVar25 = param_1[0xd] +
                         (ulong)(((((uint)pbVar35[-1] | uVar47 << 8) & *(uint *)(param_1 + 0xc)) <<
                                 (ulong)(*(uint *)((long)param_1 + 0xbc) & 0x1f)) * 3) * 2;
                bVar11 = *pbVar35;
                uVar17 = *(uint *)((long)param_1 + 0x44);
                *(uint *)((long)param_1 + 0x44) = (uint)(byte)(&_kLiteralNextStates)[uVar17];
                if (uVar17 < 7) {
                  _LitEnc_Encode(param_1 + 0xe,lVar25);
                }
                else {
                  uVar17 = *(uint *)(param_1 + 0xe);
                  uVar32 = bVar11 | 0x100;
                  uVar18 = 0x100;
                  uVar20 = (uint)pbVar35[-(ulong)*puVar53];
                  do {
                    uVar57 = (uVar18 & uVar20 << 1) + uVar18 + (uVar32 >> 8);
                    uVar43 = uVar32 >> 7 & 1;
                    uVar12 = *(ushort *)(lVar25 + (ulong)uVar57 * 2);
                    uVar52 = (uVar17 >> 0xb) * (uint)uVar12;
                    uVar49 = -uVar43;
                    uVar13 = uVar52 & uVar49;
                    param_1[0xf] = param_1[0xf] + (ulong)uVar13;
                    uVar43 = uVar43 - 1;
                    uVar17 = ((uVar17 & uVar49) - uVar13) + (uVar52 & uVar43);
                    *(ushort *)(lVar25 + (ulong)uVar57 * 2) =
                         uVar12 + (short)(((uVar43 & 0x7e1) - (uint)uVar12) + 0x1f >> 5);
                    if (uVar17 >> 0x18 == 0) {
                      uVar17 = uVar17 * 0x100;
                      _RangeEnc_ShiftLow(param_1 + 0xe);
                    }
                    uVar18 = uVar18 & ((uVar20 ^ uVar32) << 1 ^ 0xffffffff);
                    bVar16 = uVar32 < 0x8000;
                    uVar32 = uVar32 << 1;
                    uVar20 = uVar20 << 1;
                  } while (bVar16);
                  *(uint *)(param_1 + 0xe) = uVar17;
                }
              }
              else {
                uVar32 = *(uint *)(param_1 + 0xe) - uVar18;
                param_1[0xf] = param_1[0xf] + (ulong)uVar18;
                *(ushort *)((long)param_1 + uVar34 * 2 + lVar25) = uVar12 - (uVar12 >> 5);
                if (uVar32 >> 0x18 == 0) {
                  uVar32 = uVar32 * 0x100;
                  _RangeEnc_ShiftLow(param_1 + 0xe);
                  uVar24 = (ulong)*(uint *)((long)param_1 + 0x44);
                }
                uVar12 = *(ushort *)((long)param_1 + uVar24 * 2 + 0x2320);
                uVar18 = (uVar32 >> 0xb) * (uint)uVar12;
                if (uVar17 < 4) {
                  uVar32 = uVar32 - uVar18;
                  param_1[0xf] = param_1[0xf] + (ulong)uVar18;
                  *(ushort *)((long)param_1 + uVar24 * 2 + 0x2320) = uVar12 - (uVar12 >> 5);
                  if (uVar32 >> 0x18 == 0) {
                    uVar32 = uVar32 * 0x100;
                    _RangeEnc_ShiftLow(param_1 + 0xe);
                    uVar24 = (ulong)*(uint *)((long)param_1 + 0x44);
                  }
                  uVar12 = *(ushort *)((long)param_1 + uVar24 * 2 + 0x2338);
                  uVar18 = (uVar32 >> 0xb) * (uint)uVar12;
                  if (uVar17 == 0) {
                    *(ushort *)((long)param_1 + uVar24 * 2 + 0x2338) =
                         uVar12 + (short)(0x800 - uVar12 >> 5);
                    if (uVar18 >> 0x18 == 0) {
                      uVar18 = uVar18 * 0x100;
                      _RangeEnc_ShiftLow(param_1 + 0xe);
                      uVar24 = (ulong)*(uint *)((long)param_1 + 0x44);
                    }
                    lVar25 = uVar24 * 0x20 + 0x2500;
                    uVar12 = *(ushort *)((long)param_1 + uVar34 * 2 + lVar25);
                    uVar17 = (uVar18 >> 0xb) * (uint)uVar12;
                    if (uVar48 == 1) {
                      *(ushort *)((long)param_1 + uVar34 * 2 + lVar25) =
                           uVar12 + (short)(0x800 - uVar12 >> 5);
                      *(uint *)((long)param_1 + 0x44) = (uint)(byte)(&_kShortRepNextStates)[uVar24];
                      uVar18 = uVar17;
                    }
                    else {
                      uVar18 = uVar18 - uVar17;
                      param_1[0xf] = param_1[0xf] + (ulong)uVar17;
                      *(ushort *)((long)param_1 + uVar34 * 2 + lVar25) = uVar12 - (uVar12 >> 5);
                    }
                  }
                  else {
                    uVar32 = uVar32 - uVar18;
                    param_1[0xf] = param_1[0xf] + (ulong)uVar18;
                    *(ushort *)((long)param_1 + uVar24 * 2 + 0x2338) = uVar12 - (uVar12 >> 5);
                    if (uVar32 >> 0x18 == 0) {
                      uVar32 = uVar32 * 0x100;
                      _RangeEnc_ShiftLow(param_1 + 0xe);
                      uVar24 = (ulong)*(uint *)((long)param_1 + 0x44);
                    }
                    uVar12 = *(ushort *)((long)param_1 + uVar24 * 2 + 0x2350);
                    uVar18 = (uVar32 >> 0xb) * (uint)uVar12;
                    if (uVar17 == 1) {
                      *(ushort *)((long)param_1 + uVar24 * 2 + 0x2350) =
                           uVar12 + (short)(0x800 - uVar12 >> 5);
                      uVar36 = *(undefined4 *)((long)param_1 + 0x54);
                    }
                    else {
                      uVar32 = uVar32 - uVar18;
                      param_1[0xf] = param_1[0xf] + (ulong)uVar18;
                      *(ushort *)((long)param_1 + uVar24 * 2 + 0x2350) = uVar12 - (uVar12 >> 5);
                      if (uVar32 >> 0x18 == 0) {
                        uVar32 = uVar32 * 0x100;
                        _RangeEnc_ShiftLow(param_1 + 0xe);
                        uVar24 = (ulong)*(uint *)((long)param_1 + 0x44);
                      }
                      uVar12 = *(ushort *)((long)param_1 + uVar24 * 2 + 0x2368);
                      uVar18 = (uVar32 >> 0xb) * (uint)uVar12;
                      if (uVar17 == 2) {
                        sVar1 = (short)(0x800 - uVar12 >> 5);
                        uVar36 = *(undefined4 *)(param_1 + 0xb);
                      }
                      else {
                        uVar61 = (ulong)uVar18;
                        uVar18 = uVar32 - uVar18;
                        param_1[0xf] = param_1[0xf] + uVar61;
                        sVar1 = -(uVar12 >> 5);
                        uVar36 = *(undefined4 *)((long)param_1 + 0x5c);
                        *(undefined4 *)((long)param_1 + 0x5c) = *(undefined4 *)(param_1 + 0xb);
                      }
                      *(ushort *)((long)param_1 + uVar24 * 2 + 0x2368) = uVar12 + sVar1;
                      *(undefined4 *)(param_1 + 0xb) = *(undefined4 *)((long)param_1 + 0x54);
                    }
                    uVar31 = *(undefined4 *)(param_1 + 10);
                    *(undefined4 *)(param_1 + 10) = uVar36;
                    *(undefined4 *)((long)param_1 + 0x54) = uVar31;
                  }
                  if (uVar18 >> 0x18 == 0) {
                    uVar18 = uVar18 << 8;
                    _RangeEnc_ShiftLow(param_1 + 0xe);
                  }
                  *(uint *)(param_1 + 0xe) = uVar18;
                  if (uVar48 != 1) {
                    _LenEnc_Encode(param_1 + 0x5b0,param_1 + 0xe,uVar48 - 2,uVar34);
                    *(int *)((long)param_1 + 0xec) = *(int *)((long)param_1 + 0xec) + -1;
                    *(uint *)((long)param_1 + 0x44) =
                         (uint)(byte)(&_kRepNextStates)[*(uint *)((long)param_1 + 0x44)];
                  }
                }
                else {
                  *(ushort *)((long)param_1 + uVar24 * 2 + 0x2320) =
                       uVar12 + (short)(0x800 - uVar12 >> 5);
                  if (uVar18 >> 0x18 == 0) {
                    uVar18 = uVar18 * 0x100;
                    _RangeEnc_ShiftLow(param_1 + 0xe);
                    uVar24 = (ulong)*(uint *)((long)param_1 + 0x44);
                  }
                  *(uint *)(param_1 + 0xe) = uVar18;
                  *(uint *)((long)param_1 + 0x44) = (uint)(byte)(&_kMatchNextStates)[uVar24];
                  uVar32 = uVar48 - 2;
                  _LenEnc_Encode(param_1 + 0x530,param_1 + 0xe,uVar32,uVar34);
                  uVar20 = uVar17 - 4;
                  *(undefined4 *)((long)param_1 + 0x5c) = *(undefined4 *)(param_1 + 0xb);
                  *(undefined8 *)((long)param_1 + 0x54) = param_1[10];
                  *(uint *)(param_1 + 10) = uVar17 - 3;
                  *(int *)(param_1 + 0x1d) = *(int *)(param_1 + 0x1d) + 1;
                  uVar57 = 0x1e - (int)LZCOUNT(uVar20);
                  uVar18 = uVar20;
                  if (1 < uVar20) {
                    uVar18 = (uVar20 >> (ulong)(uVar57 & 0x1f)) + uVar57 * 2;
                  }
                  uVar57 = uVar18 + 0x40;
                  uVar24 = (ulong)*(uint *)(param_1 + 0xe);
                  if (4 < uVar48) {
                    uVar32 = 3;
                  }
                  lVar25 = (ulong)uVar32 * 0x80 + 0x2680;
                  do {
                    uVar49 = uVar57 >> 5 & 1;
                    uVar12 = *(ushort *)((long)param_1 + (ulong)(uVar57 >> 6) * 2 + lVar25);
                    uVar13 = (int)(uVar24 >> 0xb) * (uint)uVar12;
                    uVar52 = -uVar49;
                    uVar32 = uVar13 & uVar52;
                    param_1[0xf] = param_1[0xf] + (ulong)uVar32;
                    uVar49 = uVar49 - 1;
                    uVar32 = (((uint)uVar24 & uVar52) - uVar32) + (uVar13 & uVar49);
                    *(ushort *)((long)param_1 + (ulong)(uVar57 >> 6) * 2 + lVar25) =
                         uVar12 + (short)(((uVar49 & 0x7e1) - (uint)uVar12) + 0x1f >> 5);
                    if (uVar32 >> 0x18 == 0) {
                      uVar32 = uVar32 * 0x100;
                      _RangeEnc_ShiftLow(param_1 + 0xe);
                    }
                    uVar24 = (ulong)uVar32;
                    uVar57 = uVar57 << 1;
                  } while (uVar57 < 0x1000);
                  *(uint *)(param_1 + 0xe) = uVar32;
                  if (3 < uVar20) {
                    if (uVar20 < 0x80) {
                      uVar17 = (uVar18 >> 1) - 1;
                      lVar25 = (ulong)((uVar18 & 1 | 2) << (ulong)(uVar17 & 0x1f)) * 2 + 0x2880;
                      uVar34 = 1;
                      do {
                        uVar32 = uVar20 & 1;
                        uVar12 = *(ushort *)((long)param_1 + uVar34 * 2 + lVar25);
                        uVar57 = (int)(uVar24 >> 0xb) * (uint)uVar12;
                        uVar18 = uVar57 & -uVar32;
                        param_1[0xf] = param_1[0xf] + (ulong)uVar18;
                        uVar18 = (((uint)uVar24 & -uVar32) - uVar18) + (uVar57 & uVar32 - 1);
                        *(ushort *)((long)param_1 + uVar34 * 2 + lVar25) =
                             uVar12 + (short)(((uVar32 - 1 & 0x7e1) - (uint)uVar12) + 0x1f >> 5);
                        if (uVar18 >> 0x18 == 0) {
                          uVar18 = uVar18 * 0x100;
                          _RangeEnc_ShiftLow(param_1 + 0xe);
                        }
                        uVar24 = (ulong)uVar18;
                        uVar20 = uVar20 >> 1;
                        uVar34 = (ulong)(uVar32 | (int)uVar34 << 1);
                        uVar17 = uVar17 - 1;
                      } while (uVar17 != 0);
                      *(uint *)(param_1 + 0xe) = uVar18;
                    }
                    else {
                      iVar51 = (uVar20 | 0xf) << (ulong)(0x21 - (uVar18 >> 1) & 0x1f);
                      do {
                        uVar34 = uVar24 >> 1;
                        param_1[0xf] = param_1[0xf] + (ulong)(iVar51 >> 0x1f & (uint)uVar24 >> 1);
                        if ((uint)uVar24 >> 0x19 == 0) {
                          uVar34 = (ulong)(uint)((int)uVar34 << 8);
                          _RangeEnc_ShiftLow(param_1 + 0xe);
                        }
                        iVar51 = iVar51 * 2;
                        uVar24 = uVar34;
                      } while (iVar51 != -0x10000000);
                      uVar12 = *(ushort *)((long)param_1 + 0x2302);
                      uVar32 = (int)(uVar34 >> 0xb) * (uint)uVar12;
                      iVar51 = (int)((ulong)uVar17 & 1);
                      uVar57 = -iVar51;
                      uVar18 = uVar32 & uVar57;
                      lVar25 = param_1[0xf] + (ulong)uVar18;
                      param_1[0xf] = lVar25;
                      uVar13 = iVar51 - 1;
                      uVar18 = (((uint)uVar34 & uVar57) - uVar18) + (uVar32 & uVar13);
                      *(ushort *)((long)param_1 + 0x2302) =
                           uVar12 + (short)(((uVar13 & 0x7e1) - (uint)uVar12) + 0x1f >> 5);
                      if (uVar18 >> 0x18 == 0) {
                        uVar18 = uVar18 * 0x100;
                        _RangeEnc_ShiftLow(param_1 + 0xe);
                        lVar25 = param_1[0xf];
                      }
                      uVar24 = (ulong)uVar17 & 1 | 2;
                      uVar57 = uVar17 >> 1 & 1;
                      uVar12 = *(ushort *)((long)param_1 + uVar24 * 2 + 0x2300);
                      uVar32 = (uVar18 >> 0xb) * (uint)uVar12;
                      uVar17 = uVar32 & -uVar57;
                      lVar25 = lVar25 + (ulong)uVar17;
                      param_1[0xf] = lVar25;
                      uVar17 = ((uVar18 & -uVar57) - uVar17) + (uVar32 & uVar57 - 1);
                      *(ushort *)((long)param_1 + uVar24 * 2 + 0x2300) =
                           uVar12 + (short)(((uVar57 - 1 & 0x7e1) - (uint)uVar12) + 0x1f >> 5);
                      if (uVar17 >> 0x18 == 0) {
                        uVar17 = uVar17 * 0x100;
                        _RangeEnc_ShiftLow(param_1 + 0xe);
                        lVar25 = param_1[0xf];
                      }
                      uVar57 = uVar57 | (int)uVar24 << 1;
                      uVar13 = uVar20 >> 2 & 1;
                      uVar12 = *(ushort *)((long)param_1 + (ulong)uVar57 * 2 + 0x2300);
                      uVar32 = (uVar17 >> 0xb) * (uint)uVar12;
                      uVar18 = uVar32 & -uVar13;
                      lVar25 = lVar25 + (ulong)uVar18;
                      param_1[0xf] = lVar25;
                      uVar17 = ((uVar17 & -uVar13) - uVar18) + (uVar32 & uVar13 - 1);
                      *(ushort *)((long)param_1 + (ulong)uVar57 * 2 + 0x2300) =
                           uVar12 + (short)(((uVar13 - 1 & 0x7e1) - (uint)uVar12) + 0x1f >> 5);
                      if (uVar17 >> 0x18 == 0) {
                        uVar17 = uVar17 * 0x100;
                        _RangeEnc_ShiftLow(param_1 + 0xe);
                        lVar25 = param_1[0xf];
                      }
                      uVar13 = uVar13 | uVar57 << 1;
                      uVar57 = uVar20 >> 3 & 1;
                      uVar12 = *(ushort *)((long)param_1 + (ulong)uVar13 * 2 + 0x2300);
                      uVar32 = (uVar17 >> 0xb) * (uint)uVar12;
                      uVar20 = -uVar57;
                      uVar18 = uVar32 & uVar20;
                      param_1[0xf] = lVar25 + (ulong)uVar18;
                      uVar57 = uVar57 - 1;
                      uVar17 = ((uVar17 & uVar20) - uVar18) + (uVar32 & uVar57);
                      *(ushort *)((long)param_1 + (ulong)uVar13 * 2 + 0x2300) =
                           uVar12 + (short)(((uVar57 & 0x7e1) - (uint)uVar12) + 0x1f >> 5);
                      if (uVar17 >> 0x18 == 0) {
                        uVar17 = uVar17 * 0x100;
                        _RangeEnc_ShiftLow(param_1 + 0xe);
                      }
                      *(uint *)(param_1 + 0xe) = uVar17;
                    }
                  }
                }
              }
              uVar61 = (ulong)(uVar48 + uVar47);
              iVar51 = *(int *)((long)param_1 + 0x4c) - uVar48;
              *(int *)((long)param_1 + 0x4c) = iVar51;
            } while (iVar51 != 0);
            if (*(int *)((long)param_1 + 0xcc) == 0) {
              if (0x3f < *(uint *)(param_1 + 0x1d)) {
                _FillAlignPrices(param_1);
                _FillDistancesPrices(param_1);
                _LenPriceEnc_UpdateTables
                          (param_1 + 0x630,1 << (ulong)(*(uint *)((long)param_1 + 0xc4) & 0x1f),
                           param_1 + 0x530,puVar2);
              }
              if (*(int *)((long)param_1 + 0xec) < 1) {
                *(undefined4 *)((long)param_1 + 0xec) = 0x40;
                _LenPriceEnc_UpdateTables
                          ((long)param_1 + 0x7584,
                           1 << (ulong)(*(uint *)((long)param_1 + 0xc4) & 0x1f),param_1 + 0x5b0,
                           puVar2);
              }
            }
            uVar24 = (*(code *)param_1[2])(*param_1);
            uVar34 = uVar61;
            if ((int)uVar24 == 0) goto LAB_10001117c;
            uVar47 = (uVar48 + uVar47) - iVar30;
            if (param_2 != 0) {
              if ((param_3 <= uVar47 + 0x92c) ||
                 ((ulong)param_2 <=
                  ((param_1[0x15] + param_1[0x11]) - param_1[0x13]) + param_1[0x10] + 0x4000))
              goto LAB_10001117c;
              goto LAB_10000f090;
            }
          } while (uVar47 < 0x20000);
          param_1[0x1c] = param_1[0x1c] + (ulong)uVar47;
          if (*(long *)PTR____stack_chk_guard_100180c30 == local_80) {
            _CheckErrors(param_1);
            return;
          }
        }
        goto LAB_100011244;
      }
    }
    else {
      uVar24 = (ulong)*(uint *)(param_1 + 0x1f);
    }
  }
  else if ((*(int *)((long)param_1 + 0xfc) == 0) ||
          (uVar24 = _MatchFinderMt_InitMt(param_1 + 0x20), (int)uVar24 == 0)) {
    (*(code *)param_1[1])(*param_1);
    *(undefined4 *)((long)param_1 + 0xdc) = 0;
    goto LAB_10000ee38;
  }
  if (*(long *)PTR____stack_chk_guard_100180c30 == local_80) {
    return;
  }
LAB_100011244:
                    /* WARNING: Subroutine does not return */
  ___stack_chk_fail(uVar24);
}

