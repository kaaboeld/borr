function SetProperty @ 10009d364
requested OutHandlerSetProperty


/* NArchive::N7z::COutHandler::SetProperty(wchar_t const*, tagPROPVARIANT const&) */

ulong __thiscall
NArchive::N7z::COutHandler::SetProperty(COutHandler *this,wchar_t *param_1,tagPROPVARIANT *param_2)

{
  uint uVar1;
  int iVar2;
  uint uVar3;
  ulong uVar4;
  long lVar5;
  ulong uVar6;
  undefined **ppuVar7;
  long lVar8;
  uint local_58;
  uint uStack_54;
  wchar_t *local_50;
  int local_48;
  
  uVar6 = 0x80070057;
  ::UString::UString((UString *)&local_50,param_1);
  MyStringLower_Ascii(local_50);
  if (local_48 == 0) goto LAB_10009d458;
  if (*local_50 == L's') {
    ::UString::Delete((UString *)&local_50,0);
    if (local_48 == 0) {
      uVar4 = SetSolidFromPROPVARIANT(this,param_2);
    }
    else {
      if (*(short *)param_2 != 0) goto LAB_10009d458;
      uVar4 = SetSolidFromString(this,(UString *)&local_50);
    }
  }
  else {
    iVar2 = ParseStringToUInt32((UString *)&local_50,&uStack_54);
    if (iVar2 == 0) {
      uVar4 = StringsAreEqual_Ascii(local_50,"rsfx");
      if ((uVar4 & 1) == 0) {
        uVar4 = StringsAreEqual_Ascii(local_50,"hc");
        if ((uVar4 & 1) == 0) {
          iVar2 = StringsAreEqual_Ascii(local_50,"hcf");
          if (iVar2 != 0) {
            local_58 = CONCAT31(local_58._1_3_,1);
            uVar3 = PROPVARIANT_to_bool(param_2,(bool *)&local_58);
            uVar1 = 0;
            if (local_58._0_1_ == false) {
              uVar1 = 0x80070057;
            }
            if (uVar3 != 0) {
              uVar1 = uVar3;
            }
            uVar6 = (ulong)uVar1;
            goto LAB_10009d458;
          }
          iVar2 = StringsAreEqual_Ascii(local_50,"he");
          if (iVar2 != 0) {
            uVar6 = PROPVARIANT_to_bool(param_2,(bool *)(this + 0x95));
            if ((int)uVar6 == 0) {
              this[0x94] = (COutHandler)0x1;
            }
            goto LAB_10009d458;
          }
          uVar4 = CHandlerTimeOptions::Parse
                            ((CHandlerTimeOptions *)(this + 0x98),(UString *)&local_50,param_2,
                             (bool *)&local_58);
          if ((int)uVar4 == 0) {
            if (local_58._0_1_ != true) {
              iVar2 = StringsAreEqual_Ascii(local_50,"tr");
              if (iVar2 != 0) {
                uVar6 = PROPVARIANT_to_bool(param_2,(bool *)(this + 0xa4));
                if ((int)uVar6 == 0) {
                  this[0xa5] = (COutHandler)0x1;
                }
                goto LAB_10009d458;
              }
              uVar4 = StringsAreEqual_Ascii(local_50,"mtf");
              if ((uVar4 & 1) == 0) {
                iVar2 = StringsAreEqual_Ascii(local_50,"qs");
                if (iVar2 == 0) {
                  iVar2 = IsString1PrefixedByString2_NoCase_Ascii(local_50,"yv");
                  if (iVar2 != 0) {
                    ::UString::Delete((UString *)&local_50,0,2);
                    local_58 = 0x10000;
                    uVar6 = ParsePropToUInt32((UString *)&local_50,param_2,&local_58);
                    if ((int)uVar6 == 0) {
                      *(uint *)(this + 0xa8) = local_58;
                    }
                    goto LAB_10009d458;
                  }
                  iVar2 = IsString1PrefixedByString2_NoCase_Ascii(local_50,"yf");
                  if (iVar2 != 0) {
                    ::UString::Delete((UString *)&local_50,0,2);
                    uVar4 = StringsAreEqualNoCase_Ascii(local_50,"a");
                    if ((uVar4 & 1) == 0) {
                      iVar2 = StringsAreEqualNoCase_Ascii(local_50,"d");
                      if (iVar2 == 0) goto LAB_10009d458;
                      lVar5 = 0xc0;
                    }
                    else {
                      lVar5 = 0xb0;
                    }
                    if (*(short *)param_2 == 8) {
                      ppuVar7 = &PTR_s_Delta_100177530;
                      lVar8 = 0xc;
                      do {
                        iVar2 = StringsAreEqualNoCase_Ascii(*(wchar_t **)(param_2 + 8),*ppuVar7);
                        if (iVar2 != 0) {
                          CRecordVector<unsigned_int>::AddToUniqueSorted
                                    ((CRecordVector<unsigned_int> *)(this + lVar5),
                                     *(uint *)(ppuVar7 + -1));
                          uVar6 = 0;
                          break;
                        }
                        ppuVar7 = ppuVar7 + 2;
                        lVar8 = lVar8 + -1;
                      } while (lVar8 != 0);
                    }
                    goto LAB_10009d458;
                  }
                  goto LAB_10009d3f0;
                }
                lVar5 = 0x92;
              }
              else {
                lVar5 = 0xa6;
              }
              goto LAB_10009d448;
            }
            if (*(int *)(this + 0xa0) + 1U < 0x19) {
              uVar4 = 0x80070057;
              if ((1 << (ulong)(*(int *)(this + 0xa0) + 1U & 0x1f) & 0x1000013U) != 0) {
                uVar4 = 0;
              }
            }
            else {
              uVar4 = 0x80070057;
            }
          }
          goto LAB_10009d454;
        }
        lVar5 = 0x93;
      }
      else {
        lVar5 = 0xa7;
      }
LAB_10009d448:
      uVar4 = PROPVARIANT_to_bool(param_2,(bool *)(this + lVar5));
    }
    else {
LAB_10009d3f0:
      uVar4 = CMultiMethodProps::SetProperty((CMultiMethodProps *)this,local_50,param_2);
    }
  }
LAB_10009d454:
  uVar6 = uVar4;
LAB_10009d458:
  if (local_50 != (wchar_t *)0x0) {
    operator_delete__(local_50);
  }
  return uVar6;
}

