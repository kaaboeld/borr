function SetProperties @ 10009d6ec
requested HandlerSetProperties


/* NArchive::N7z::CHandler::SetProperties(wchar_t const* const*, tagPROPVARIANT const*, unsigned
   int) */

ulong __thiscall
NArchive::N7z::CHandler::SetProperties
          (CHandler *this,wchar_t **param_1,tagPROPVARIANT *param_2,uint param_3)

{
  CRecordVector<NArchive::NSquashfs::CItem> *this_00;
  uint uVar1;
  undefined8 uVar2;
  bool bVar3;
  int iVar4;
  uint uVar5;
  ulong uVar6;
  undefined8 *puVar7;
  uint *puVar8;
  int *piVar9;
  long lVar10;
  ulong uVar11;
  ulong uVar12;
  uint local_84;
  undefined8 local_80;
  uint local_78 [2];
  wchar_t *local_70;
  int local_68;
  
  uVar11 = (ulong)param_3;
  *(undefined4 *)(this + 0x2e0) = 0;
  COutHandler::InitProps((COutHandler *)(this + 0x28));
  this_00 = (CRecordVector<NArchive::NSquashfs::CItem> *)(this + 0x2d8);
  if (param_3 != 0) {
    uVar12 = (ulong)param_3;
    do {
      ::UString::UString((UString *)&local_70,*param_1);
      MyStringLower_Ascii(local_70);
      if (local_68 == 0) {
LAB_10009d780:
        bVar3 = true;
        uVar11 = 0x80070057;
      }
      else {
        iVar4 = FindCharPosInString(local_70,L':');
        if ((iVar4 < 0) || (*local_70 != L'b')) {
          uVar5 = COutHandler::SetProperty((COutHandler *)(this + 0x28),local_70,param_2);
          bVar3 = uVar5 != 0;
          if (!bVar3) {
            uVar5 = (uint)uVar11;
          }
          uVar11 = (ulong)uVar5;
        }
        else {
          if (*(short *)param_2 != 0) goto LAB_10009d780;
          ::UString::Delete((UString *)&local_70,0);
          uVar6 = ParseBond((UString *)&local_70,(uint *)&local_80,(uint *)((ulong)&local_80 | 4));
          if ((int)uVar6 == 0) {
            if (*local_70 == L':') {
              ::UString::Delete((UString *)&local_70,0);
              local_84 = 0;
              uVar6 = ParseBond((UString *)&local_70,local_78,&local_84);
              uVar5 = local_78[0];
              uVar2 = local_80;
              if ((int)uVar6 != 0) goto LAB_10009d7ec;
              if (!(local_84 != 0 || local_68 != 0)) {
                CRecordVector<NArchive::NSquashfs::CItem>::ReserveOnePosition(this_00);
                uVar1 = *(uint *)(this + 0x2e0);
                *(uint *)(this + 0x2e0) = uVar1 + 1;
                puVar7 = (undefined8 *)(*(long *)(this + 0x2d8) + (ulong)uVar1 * 0xc);
                *puVar7 = uVar2;
                *(uint *)(puVar7 + 1) = uVar5;
                bVar3 = false;
                goto LAB_10009d7a8;
              }
            }
            bVar3 = true;
            uVar11 = 0x80070057;
          }
          else {
LAB_10009d7ec:
            uVar11 = uVar6;
            bVar3 = true;
          }
        }
      }
LAB_10009d7a8:
      if (local_70 != (wchar_t *)0x0) {
        operator_delete__(local_70);
      }
      if (bVar3) {
        return uVar11;
      }
      param_2 = param_2 + 0x10;
      uVar12 = uVar12 - 1;
      param_1 = param_1 + 1;
    } while (uVar12 != 0);
  }
  uVar5 = *(uint *)(this + 0x68);
  if (uVar5 != 0) {
    uVar11 = 0;
    do {
      lVar10 = *(long *)(*(long *)(this + 0x60) + uVar11 * 8);
      if ((*(int *)(lVar10 + 0x18) != 0) || (*(int *)(lVar10 + 8) != 0)) goto LAB_10009d8bc;
      uVar11 = uVar11 + 1;
    } while (uVar5 != uVar11);
    uVar11 = (ulong)uVar5;
LAB_10009d8bc:
    uVar5 = (uint)uVar11;
    if (uVar5 != 0) {
      uVar11 = (ulong)*(uint *)(this + 0x2e0);
      if (*(uint *)(this + 0x2e0) != 0) {
        puVar8 = (uint *)(*(long *)this_00 + 8);
        uVar12 = uVar11;
        do {
          if (*puVar8 < uVar5) {
            return 0x80070057;
          }
          if (puVar8[-2] < uVar5) {
            return 0x80070057;
          }
          puVar8 = puVar8 + 3;
          uVar12 = uVar12 - 1;
        } while (uVar12 != 0);
        piVar9 = (int *)(*(long *)this_00 + 8);
        do {
          *piVar9 = *piVar9 - uVar5;
          piVar9[-2] = piVar9[-2] - uVar5;
          piVar9 = piVar9 + 3;
          uVar11 = uVar11 - 1;
        } while (uVar11 != 0);
      }
      CObjectVector<COneMethodInfo>::DeleteFrontal
                ((CObjectVector<COneMethodInfo> *)(this + 0x60),uVar5);
    }
  }
  uVar11 = (ulong)*(uint *)(this + 0x2e0);
  if (*(uint *)(this + 0x2e0) != 0) {
    puVar8 = (uint *)(*(long *)(this + 0x2d8) + 8);
    do {
      if ((*(uint *)(this + 0x68) <= *puVar8) || (*(uint *)(this + 0x68) <= puVar8[-2])) {
        return 0x80070057;
      }
      puVar8 = puVar8 + 3;
      uVar11 = uVar11 - 1;
    } while (uVar11 != 0);
  }
  return 0;
}

