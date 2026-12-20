function SetMainMethod @ 10009bf24
requested SetMainMethod


/* NArchive::N7z::CHandler::SetMainMethod(NArchive::N7z::CCompressionMethodMode&) */

undefined8 __thiscall
NArchive::N7z::CHandler::SetMainMethod(CHandler *this,CCompressionMethodMode *param_1)

{
  char *pcVar1;
  bool bVar2;
  uint uVar3;
  uint uVar4;
  CHandler *this_00;
  undefined8 uVar5;
  ulong uVar6;
  long lVar7;
  int iVar8;
  uint uVar9;
  ulong uVar10;
  ulong uVar11;
  long lVar12;
  int *piVar13;
  ulong uVar14;
  COneMethodInfo *this_01;
  bool bVar15;
  CHandler *local_80;
  long local_70;
  uint local_68;
  
  CRecordVector<NArchive::N7z::CBond2>::operator=
            ((CRecordVector<NArchive::N7z::CBond2> *)(param_1 + 0x10),
             (CRecordVector *)(this + 0x2d8));
  CObjectVector<COneMethodInfo>::CObjectVector
            ((CObjectVector<COneMethodInfo> *)&local_70,(CObjectVector *)(this + 0x60));
  uVar10 = (ulong)local_68;
  if (local_68 == 0) {
LAB_10009bfac:
    lVar12 = CObjectVector<COneMethodInfo>::AddNew((CObjectVector<COneMethodInfo> *)&local_70);
    pcVar1 = "Copy";
    if (*(int *)(this + 0x50) != 0) {
      pcVar1 = "LZMA2";
    }
    ::AString::operator=((AString *)(lVar12 + 0x10),pcVar1);
    param_1[0x20] = (CCompressionMethodMode)0x1;
  }
  else {
    uVar14 = 0;
    do {
      lVar12 = *(long *)(local_70 + uVar14 * 8);
      if (*(int *)(lVar12 + 0x18) == 0) {
        ::AString::operator=((AString *)(lVar12 + 0x10),"LZMA2");
        uVar10 = (ulong)local_68;
      }
      uVar14 = uVar14 + 1;
    } while (uVar14 < uVar10);
    if (uVar10 == 0) goto LAB_10009bfac;
  }
  if (*(int *)(this + 0x88) != 0) {
    uVar10 = (ulong)*(uint *)(param_1 + 0x18);
    if (*(uint *)(param_1 + 0x18) != 0) {
      piVar13 = (int *)(*(long *)(param_1 + 0x10) + 8);
      do {
        *piVar13 = *piVar13 + 1;
        piVar13[-2] = piVar13[-2] + 1;
        piVar13 = piVar13 + 3;
        uVar10 = uVar10 - 1;
      } while (uVar10 != 0);
    }
    CObjectVector<COneMethodInfo>::Insert
              ((CObjectVector<COneMethodInfo> *)&local_70,0,(COneMethodInfo *)(this + 0x70));
    param_1[0x21] = (CCompressionMethodMode)0x1;
  }
  if (local_68 == 0) {
    if (((byte)this[0xb8] & 1) != 0) goto LAB_10009c32c;
    uVar5 = 0;
  }
  else {
    uVar10 = 0;
    bVar2 = false;
    do {
      local_80 = this + 0xb8;
      this_01 = *(COneMethodInfo **)(local_70 + uVar10 * 8);
      CMultiMethodProps::SetGlobalLevelTo((CMultiMethodProps *)(this + 0x28),this_01);
      uVar3 = CMethodProps::FindProp((CMethodProps *)this_01,0xd);
      if ((((int)uVar3 < 0) ||
          (lVar12 = *(long *)(*(long *)this_01 + (ulong)uVar3 * 8), *(short *)(lVar12 + 8) != 0x13))
         || (*(int *)(lVar12 + 0x10) < 0)) {
        CMultiMethodProps::SetMethodThreadsTo_IfNotFinded
                  ((CMethodProps *)this_01,*(uint *)(param_1 + 0x28));
        bVar15 = false;
      }
      else {
        bVar15 = true;
      }
      if (1 < *(uint *)(param_1 + 0x2c)) {
        CMultiMethodProps::Set_Method_NumThreadGroups_IfNotFinded
                  ((CMethodProps *)this_01,*(uint *)(param_1 + 0x2c));
      }
      this_00 = (CHandler *)
                CObjectVector<NArchive::N7z::CMethodFull>::AddNew
                          ((CObjectVector<NArchive::N7z::CMethodFull> *)param_1);
      uVar5 = PropsMethod_To_FullMethod(this_00,(CMethodFull *)this_00,this_01);
      if ((int)uVar5 != 0) goto LAB_10009c33c;
      this_00[0x24] = (CHandler)0x1;
      *(undefined4 *)(this_00 + 0x20) = *(undefined4 *)(param_1 + 0x28);
      lVar12 = *(long *)(this_00 + 0x10);
      if (lVar12 < 0x40108) {
        if ((lVar12 == 0x21) || (lVar12 == 0x30101)) {
          uVar14 = CMethodProps::Get_Lzma_DicSize((CMethodProps *)this_01);
LAB_10009c194:
          if (*(long *)(this_00 + 0x10) != 0x21) goto LAB_10009c2a8;
          uVar6 = CMethodProps::Get_Xz_BlockSize((CMethodProps *)this_01);
          uVar11 = uVar14 * 4;
          if (uVar11 < 0x100001) {
            uVar11 = 0x100000;
          }
          if (0xfffffff < uVar11) {
            uVar11 = 0x10000000;
          }
          if (uVar11 <= uVar14) {
            uVar11 = uVar14;
          }
          uVar11 = uVar11 * 0x40 + 0x3ffffc0;
          uVar14 = uVar11 & 0xfffffffffc000000;
          if ((uVar11 & 0xfffffffc00000000) != 0) {
            uVar14 = 0x400000000;
          }
          this_00[0x24] = (CHandler)0x0;
          if ((!bVar15 && ((byte)param_1[0x24] & 1) == 0) && (((byte)param_1[0x23] & 1) != 0)) {
            uVar4 = CMethodProps::Get_Lzma_NumThreads((CMethodProps *)this_01);
            uVar3 = 0;
            if (uVar4 != 0) {
              uVar3 = *(uint *)(param_1 + 0x28) / uVar4;
            }
            if (1 < uVar3) {
              lVar7 = CMethodProps::Get_Lzma_MemUsage((CMethodProps *)this_01,false);
              iVar8 = 1;
              if (uVar6 >> 0x1a == 0) {
                iVar8 = 2;
              }
              if (uVar6 >> 0x18 == 0) {
                iVar8 = iVar8 + 1;
              }
              if (uVar6 < 0x400000) {
                iVar8 = iVar8 + 1;
              }
              uVar9 = uVar3;
              do {
                if ((lVar7 + uVar6) * (ulong)uVar9 + uVar6 * (iVar8 + uVar9 + (uVar9 >> 3)) <=
                    *(ulong *)(param_1 + 0x40)) goto LAB_10009c284;
                uVar9 = uVar9 - 1;
              } while (1 < uVar9);
              uVar9 = 1;
LAB_10009c284:
              if (uVar9 != uVar3) {
                CMultiMethodProps::SetMethodThreadsTo_Replace((CMethodProps *)this_00,uVar9 * uVar4)
                ;
              }
            }
          }
          goto LAB_10009c2b8;
        }
        if (lVar12 == 0x30401) {
          uVar14 = CMethodProps::Get_Ppmd_MemSize((CMethodProps *)this_01);
          goto LAB_10009c194;
        }
      }
      else {
        if (lVar12 == 0x40108) {
          uVar14 = 0x8000;
        }
        else {
          if (lVar12 != 0x40109) {
            if (lVar12 != 0x40202) goto LAB_10009c2e0;
            uVar14 = CMethodProps::Get_BZip2_BlockSize((CMethodProps *)this_01);
            uVar14 = uVar14 & 0xffffffff;
            goto LAB_10009c194;
          }
          uVar14 = 0x10000;
        }
LAB_10009c2a8:
        uVar14 = uVar14 << 7;
        if (0xffffffff < uVar14) {
          uVar14 = 0x100000000;
        }
LAB_10009c2b8:
        if (((byte)*local_80 & 1) == 0) {
          if (uVar14 < 0x1000001) {
            uVar14 = 0x1000000;
          }
          *(ulong *)(this + 0xb0) = uVar14;
          this[0xb8] = (CHandler)0x1;
        }
      }
LAB_10009c2e0:
      bVar2 = (bool)(lVar12 != 0 | bVar2);
      uVar10 = uVar10 + 1;
    } while (uVar10 < local_68);
    if (((byte)*local_80 & 1) != 0) goto LAB_10009c32c;
    uVar5 = 0x100000000;
    if (!bVar2) {
      uVar5 = 0;
    }
  }
  *(undefined8 *)(this + 0xb0) = uVar5;
LAB_10009c32c:
  local_80 = this + 0xb8;
  uVar5 = 0;
  *local_80 = (CHandler)0x1;
LAB_10009c33c:
  CObjectVector<COneMethodInfo>::~CObjectVector((CObjectVector<COneMethodInfo> *)&local_70);
  return uVar5;
}

