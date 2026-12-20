function GetFilterGroup @ 1000a31bc
requested GetFilterGroup


/* NArchive::N7z::CAnalysis::GetFilterGroup(unsigned int, NArchive::N7z::CUpdateItem const&,
   NArchive::N7z::CFilterMode&) */

undefined8 __thiscall
NArchive::N7z::CAnalysis::GetFilterGroup
          (CAnalysis *this,uint param_1,CUpdateItem *param_2,CFilterMode *param_3)

{
  char *pcVar1;
  wchar_t *pwVar2;
  int *piVar3;
  uint uVar4;
  CAnalysis CVar5;
  ushort uVar6;
  short sVar7;
  uint uVar8;
  bool bVar9;
  int iVar10;
  int iVar11;
  long *plVar12;
  undefined4 uVar13;
  int *piVar14;
  ulong uVar15;
  bool bVar16;
  int iVar17;
  uint uVar18;
  uint uVar19;
  ulong uVar20;
  long lVar21;
  long lVar22;
  ulong uVar23;
  ulong local_80;
  undefined8 local_78;
  undefined4 local_70;
  ISequentialInStream *local_68;
  
  *(undefined8 *)param_3 = 0;
  *(undefined4 *)(param_3 + 8) = 0;
  local_78 = *(ulong *)param_3;
  local_70 = 0;
  iVar10 = ::UString::ReverseFind_PathSepar((UString *)(param_2 + 0x28));
  iVar11 = ::UString::ReverseFind((UString *)(param_2 + 0x28),L'.');
  CVar5 = this[0x1c];
  if ((CVar5 != (CAnalysis)0x1) || (plVar12 = *(long **)this, plVar12 == (long *)0x0)) {
    lVar22 = *(long *)(param_2 + 0x28);
    if ((*(uint *)(param_2 + 0x38) & 0xf0008000) == 0x80008000 &&
        (*(uint *)(param_2 + 0x38) & 0x490000) != 0) {
      bVar9 = 0x7ff < *(ulong *)(param_2 + 0x20);
      if ((*(ulong *)(param_2 + 0x20) < 0x800) && (((byte)CVar5 & 1) == 0)) goto LAB_1000a3278;
    }
    else {
      if (((byte)CVar5 & 1) == 0) {
LAB_1000a3278:
        if ((iVar10 < iVar11) && (lVar22 != 0)) {
          if (this[0x1a] == (CAnalysis)0x1) {
            uVar18 = *(uint *)(param_2 + 0x30);
            uVar15 = (ulong)uVar18;
            if (uVar18 != 0) {
              iVar10 = -uVar18;
              uVar20 = uVar15;
              do {
                iVar10 = iVar10 + 1;
                uVar23 = uVar20 - 1;
                iVar17 = *(int *)(*(long *)(param_2 + 0x28) + (uVar23 & 0xffffffff) * 4);
                if (iVar17 == 0x2e) {
                  if (uVar20 == (uVar15 & 0xffffffff)) break;
                  lVar21 = 0;
                  iVar17 = (int)uVar15;
                  pwVar2 = (wchar_t *)(*(long *)(param_2 + 0x28) + uVar20 * 4);
                  bVar9 = true;
                  do {
                    bVar16 = bVar9;
                    uVar15 = 0;
                    do {
                      pcVar1 = (&g_ExeUnix_Exts)[lVar21] + uVar15;
                      uVar18 = (int)uVar15 + 1;
                      uVar15 = (ulong)uVar18;
                    } while (*pcVar1 != '\0');
                    if ((iVar17 + iVar10 == uVar18) &&
                       (uVar15 = IsString1PrefixedByString2_NoCase_Ascii
                                           (pwVar2,(&g_ExeUnix_Exts)[lVar21]), (uVar15 & 1) != 0)) {
                      plVar12 = *(long **)this;
                      if (plVar12 != (long *)0x0) goto LAB_1000a33e0;
                      goto LAB_1000a3574;
                    }
                    lVar21 = 1;
                    bVar9 = false;
                  } while (bVar16);
                  ConvertStringToUInt32(pwVar2,(wchar_t **)&local_68);
                  uVar15 = uVar23;
                  if ((ulong)(uint)(iVar17 - (int)uVar20) != (long)local_68 - (long)pwVar2 >> 2)
                  break;
                }
                else if (iVar17 == 0x2f) break;
                uVar20 = uVar23;
              } while ((int)uVar23 != 0);
            }
          }
          lVar21 = 0;
          pwVar2 = (wchar_t *)(lVar22 + (ulong)(iVar11 + 1) * 4);
          do {
            uVar18 = StringsAreEqualNoCase_Ascii(pwVar2,*(char **)((long)&g_Exe_Exts + lVar21));
            if ((uVar18 & 1) != 0) break;
            bVar9 = lVar21 != 0x20;
            lVar21 = lVar21 + 8;
          } while (bVar9);
          if (uVar18 == 0) {
            iVar10 = StringsAreEqualNoCase_Ascii(pwVar2,"wav");
            if ((iVar10 == 0) || (this[0x18] != (CAnalysis)0x1)) goto LAB_1000a3994;
            goto LAB_1000a33d4;
          }
          CVar5 = this[0x19];
        }
        else {
          CVar5 = this[0x1b];
        }
        if (((byte)CVar5 & 1) == 0) goto LAB_1000a3994;
      }
LAB_1000a33d4:
      bVar9 = false;
    }
    plVar12 = *(long **)this;
    if (plVar12 != (long *)0x0) goto LAB_1000a33e0;
    if (!bVar9) goto LAB_1000a3944;
LAB_1000a3574:
    uVar13 = 10;
    goto LAB_1000a3578;
  }
LAB_1000a33e0:
  if (*(long *)(this + 0x10) != 0x4000) {
    CBuffer<unsigned_char>::Alloc((CBuffer<unsigned_char> *)(this + 8),0x4000);
    plVar12 = *(long **)this;
  }
  local_68 = (ISequentialInStream *)0x0;
  iVar10 = (**(code **)(*plVar12 + 0x18))(plVar12,param_1,&local_68,2);
  if (iVar10 == 0) {
    if (local_68 == (ISequentialInStream *)0x0) goto LAB_1000a3944;
    local_80 = 0x4000;
    iVar10 = ReadStream(local_68,*(void **)(this + 8),&local_80);
    if (local_68 != (ISequentialInStream *)0x0) {
      (**(code **)(*(long *)local_68 + 0x10))();
      local_68 = (ISequentialInStream *)0x0;
    }
    if (iVar10 != 0) goto LAB_1000a3944;
    piVar14 = *(int **)(this + 8);
    local_78 = 0;
    local_70 = 0;
    if (local_80 < 0x200) {
      if (local_80 < 0x2c) goto LAB_1000a3944;
      iVar10 = *piVar14;
LAB_1000a3494:
      if ((iVar10 == 0x46464952) && ((piVar14[2] == 0x45564157 && (piVar14[3] == 0x20746d66)))) {
        uVar18 = piVar14[4];
        if ((0xfffffffc < uVar18 - 0x13) &&
           (((short)piVar14[5] == 1 && ((*(ushort *)((long)piVar14 + 0x22) & 7) == 0)))) {
          bVar16 = false;
          iVar10 = (uint)(*(ushort *)((long)piVar14 + 0x22) >> 3) *
                   (uint)*(ushort *)((long)piVar14 + 0x16);
          if ((0xfffffeff < iVar10 - 0x101U) && ((ulong)uVar18 + 0x1c <= local_80)) {
            uVar19 = 0;
            uVar18 = uVar18 + 0x14;
            do {
              if (*(int *)((long)piVar14 + (ulong)uVar18) == 0x61746164) {
                local_78 = CONCAT44(iVar10,3);
                goto LAB_1000a357c;
              }
              uVar4 = ((int *)((long)piVar14 + (ulong)uVar18))[1];
              if (0x10000 < uVar4) goto LAB_1000a3944;
              bVar16 = false;
              if (8 < uVar19) break;
              iVar11 = uVar18 + uVar4;
              uVar18 = iVar11 + 8;
              uVar19 = uVar19 + 1;
            } while (iVar11 + 0x10 <= local_80);
          }
          goto LAB_1000a3948;
        }
      }
      goto LAB_1000a3944;
    }
    if (((((short)*piVar14 == 0x5a4d) &&
         (uVar15 = (ulong)(uint)piVar14[0xf], (piVar14[0xf] & 0xfffff007U) == 0)) &&
        (uVar15 + 0x200 <= local_80)) &&
       (piVar3 = (int *)((long)piVar14 + uVar15), *piVar3 == 0x4550)) {
      uVar18 = 0x3030103;
      uVar6 = *(ushort *)(piVar3 + 1);
      if (uVar6 < 0x200) {
        if (uVar6 < 0x1c2) {
          if (uVar6 != 0x14c) {
            if (uVar6 != 0x1c0) goto LAB_1000a36b8;
LAB_1000a3670:
            uVar18 = 0x3030501;
          }
        }
        else {
          if (uVar6 == 0x1c2) goto LAB_1000a3670;
          if (uVar6 != 0x1c4) goto LAB_1000a36b8;
          uVar18 = 0x3030701;
        }
      }
      else if (uVar6 < 0x5064) {
        if (uVar6 != 0x200) {
          if (uVar6 != 0x5032) goto LAB_1000a36b8;
          goto LAB_1000a3668;
        }
        uVar18 = 0x3030401;
      }
      else if (uVar6 == 0x5064) {
LAB_1000a3668:
        uVar18 = 0xb;
      }
      else if (uVar6 != 0x8664) {
        if (uVar6 != 0xaa64) goto LAB_1000a36b8;
        uVar18 = 10;
      }
      uVar20 = (ulong)*(ushort *)(piVar3 + 5);
      if (0x400 < uVar20) goto LAB_1000a36b8;
      uVar19 = (uint)*(ushort *)((long)piVar3 + 6);
      sVar7 = (short)piVar3[6];
      if ((sVar7 != 0x20b) && (sVar7 != 0x10b)) goto LAB_1000a36b8;
      if (((uVar15 + uVar20 + 0x18 <= local_80) && (uVar6 == 0x8664)) &&
         (0xffffffbf < *(ushort *)((long)piVar3 + 6) - 0x41)) {
        uVar15 = uVar15 + uVar20 + 0x40;
        plVar12 = (long *)((long)(piVar3 + 6) + uVar20);
        do {
          if (local_80 < (uVar15 & 0xffffffff)) break;
          if (*plVar12 == 0x6d72783436612e) {
            uVar18 = 10;
            break;
          }
          uVar15 = uVar15 + 0x28;
          uVar19 = uVar19 - 1;
          plVar12 = plVar12 + 5;
        } while (uVar19 != 0);
      }
      local_78 = (ulong)uVar18;
LAB_1000a357c:
      bVar16 = true;
    }
    else {
LAB_1000a36b8:
      iVar10 = *piVar14;
      if ((*(char *)((long)piVar14 + 6) == '\x01') && (iVar10 == 0x464c457f)) {
        if (1 < *(byte *)(piVar14 + 1) - 1) goto LAB_1000a3944;
        if (*(char *)((long)piVar14 + 5) == '\x01') {
          uVar18 = (uint)*(ushort *)((long)piVar14 + 0x12);
          bVar9 = true;
        }
        else {
          if (*(char *)((long)piVar14 + 5) != '\x02') goto LAB_1000a3944;
          bVar9 = false;
          uVar18 = (uint)(*(ushort *)((long)piVar14 + 0x12) >> 8) |
                   (*(ushort *)((long)piVar14 + 0x12) & 0xff00ff) << 8;
        }
        bVar16 = false;
        uVar13 = 0x3030103;
        if (0x27 < uVar18) {
          if (uVar18 < 0x3e) {
            if (uVar18 != 0x28) {
              if (uVar18 != 0x2b) goto LAB_1000a3948;
              goto LAB_1000a392c;
            }
            if (!bVar9) goto LAB_1000a3944;
            uVar13 = 0x3030501;
          }
          else if (uVar18 != 0x3e) {
            if (uVar18 == 0xb7) {
              if (bVar9) goto LAB_1000a3574;
            }
            else {
              if (uVar18 != 0xf3) goto LAB_1000a3948;
              if (bVar9) {
                uVar13 = 0xb;
                goto LAB_1000a3578;
              }
            }
            goto LAB_1000a3944;
          }
LAB_1000a3578:
          local_78 = CONCAT44(local_78._4_4_,uVar13);
          goto LAB_1000a357c;
        }
        if (uVar18 < 0x12) {
          if (uVar18 == 2) {
LAB_1000a392c:
            uVar13 = 0x3030805;
            goto LAB_1000a3578;
          }
          if ((uVar18 == 3) || (uVar18 == 6)) goto LAB_1000a3578;
        }
        else {
          if (uVar18 - 0x14 < 2) {
            if (!bVar9) {
              uVar13 = 0x3030205;
              goto LAB_1000a3578;
            }
            goto LAB_1000a3944;
          }
          if (uVar18 == 0x12) goto LAB_1000a392c;
        }
      }
      else {
        if (iVar10 + 0x1120532U < 2) {
          uVar18 = piVar14[1];
          bVar9 = true;
        }
        else {
          if ((iVar10 != -0x30051202) && (iVar10 != -0x31051202)) goto LAB_1000a3494;
          bVar9 = false;
          uVar18 = (piVar14[1] & 0xff00ff00U) >> 8 | (piVar14[1] & 0xff00ffU) << 8;
          uVar18 = uVar18 >> 0x10 | uVar18 << 0x10;
        }
        bVar16 = false;
        uVar19 = 0x3030103;
        if ((int)uVar18 < 0x12) {
          if (uVar18 != 7) {
            if (uVar18 == 0xc) {
              if (bVar9) {
                uVar19 = 0x3030501;
                goto LAB_1000a3868;
              }
            }
            else {
              if (uVar18 != 0xe) goto LAB_1000a3948;
              if (!bVar9) {
                uVar19 = 0x3030805;
                goto LAB_1000a3868;
              }
            }
            goto LAB_1000a3944;
          }
        }
        else {
          if ((int)uVar18 < 0x100000c) {
            if (uVar18 != 0x12) {
              if (uVar18 == 0x1000007) goto LAB_1000a3868;
              goto LAB_1000a3948;
            }
          }
          else {
            if (uVar18 == 0x100000c) {
              if (!bVar9) goto LAB_1000a3944;
              uVar19 = 10;
              goto LAB_1000a3868;
            }
            if (uVar18 != 0x1000012) goto LAB_1000a3948;
          }
          if (bVar9) goto LAB_1000a3944;
          uVar19 = 0x3030205;
        }
LAB_1000a3868:
        bVar16 = false;
        uVar18 = piVar14[4];
        uVar4 = piVar14[5];
        uVar8 = (uVar18 & 0xff00ff00) >> 8 | (uVar18 & 0xff00ff) << 8;
        if (!bVar9) {
          uVar18 = uVar8 >> 0x10 | uVar8 << 0x10;
        }
        uVar8 = (uVar4 & 0xff00ff00) >> 8 | (uVar4 & 0xff00ff) << 8;
        if (!bVar9) {
          uVar4 = uVar8 >> 0x10 | uVar8 << 0x10;
        }
        if ((uVar4 < 0x1000001) && (uVar18 < 0x40001)) {
          local_78 = (ulong)uVar19;
          goto LAB_1000a357c;
        }
      }
    }
  }
  else {
    if (local_68 != (ISequentialInStream *)0x0) {
      (**(code **)(*(long *)local_68 + 0x10))();
    }
LAB_1000a3944:
    bVar16 = false;
  }
LAB_1000a3948:
  if (((bVar16) && ((int)local_78 != 3)) && (local_78._4_4_ == 0)) {
    CFilterMode::SetDelta((CFilterMode *)&local_78);
    uVar15 = (ulong)local_78._4_4_;
    if (local_78._4_4_ < 2) goto LAB_1000a3994;
    uVar20 = 0;
    if (uVar15 != 0) {
      uVar20 = *(ulong *)(param_2 + 0x20) / uVar15;
    }
    if (*(ulong *)(param_2 + 0x20) == uVar20 * uVar15) goto LAB_1000a3994;
  }
  else if (bVar16) goto LAB_1000a3994;
  local_78 = 0;
  local_70 = 0;
LAB_1000a3994:
  *(ulong *)param_3 = local_78;
  *(undefined4 *)(param_3 + 8) = local_70;
  return 0;
}

