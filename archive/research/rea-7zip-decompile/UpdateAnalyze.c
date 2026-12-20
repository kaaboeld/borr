function Update @ 1000a41a0
requested UpdateAnalyze


/* NArchive::N7z::Update(IInStream*, NArchive::N7z::CDbEx const*,
   CObjectVector<NArchive::N7z::CUpdateItem>&, ISequentialOutStream*, IArchiveUpdateCallback*,
   NArchive::N7z::CUpdateOptions const&) */

ulong NArchive::N7z::Update
                (IInStream *param_1,CDbEx *param_2,CObjectVector *param_3,
                ISequentialOutStream *param_4,IArchiveUpdateCallback *param_5,
                CUpdateOptions *param_6)

{
  wchar_t *pwVar1;
  ulong *puVar2;
  long lVar3;
  ulong uVar4;
  ulonglong *puVar5;
  CUpdateOptions CVar6;
  uint6 uVar7;
  undefined *puVar8;
  ISequentialOutStream *pIVar9;
  CLocalProgress *pCVar10;
  long *plVar11;
  bool bVar12;
  bool bVar13;
  bool bVar14;
  char cVar15;
  uint uVar16;
  uint uVar17;
  uint uVar18;
  uint uVar19;
  int iVar20;
  int iVar21;
  ulong uVar22;
  undefined8 *puVar23;
  bool *pbVar24;
  CProps *this;
  CFolder *pCVar25;
  ISequentialInStream *pIVar26;
  long *plVar27;
  void *pvVar28;
  CFolderInStream *this_00;
  CUpdateItem *pCVar29;
  ulong uVar30;
  uint uVar31;
  uint *puVar32;
  int *piVar33;
  long lVar34;
  long lVar35;
  undefined4 *puVar36;
  long *plVar37;
  uint *puVar38;
  ulong uVar39;
  int iVar40;
  bool bVar41;
  undefined8 uVar42;
  ulonglong uVar43;
  ulong uVar44;
  CRecordVector<int> *this_01;
  long *plVar45;
  CRepackStreamBase *this_02;
  wchar_t *pwVar46;
  CMethodProps *this_03;
  ulong uVar47;
  byte bVar48;
  undefined1 uVar49;
  undefined1 uVar50;
  undefined4 uVar51;
  undefined7 uVar52;
  uint in_stack_fffffffffffff800;
  ulonglong local_7e8;
  ulong local_7d8;
  int local_7c4;
  long local_7c0;
  ulonglong local_7b0;
  ulong local_7a8;
  ulong local_7a0;
  uint local_77c;
  long *local_760 [2];
  void *local_750;
  undefined8 uStack_748;
  undefined8 local_740;
  uint local_730;
  undefined1 local_72c;
  undefined2 local_72b;
  undefined1 local_729;
  undefined1 local_728;
  byte local_727;
  long *local_718;
  undefined4 local_710;
  undefined1 local_70c;
  byte local_70b;
  undefined1 local_70a;
  ICryptoGetTextPassword local_703;
  undefined2 local_702;
  undefined5 local_700;
  undefined3 uStack_6fb;
  undefined4 uStack_6f8;
  uint uStack_6f4;
  undefined8 local_6f0;
  uint local_6e0;
  undefined1 local_6dc;
  undefined2 local_6db;
  undefined1 local_6d9;
  undefined1 local_6d8;
  byte local_6d7;
  long *local_5f8;
  ulong local_5f0;
  long local_5e8;
  uint local_5e0;
  char local_5d7;
  byte local_5d6;
  undefined4 *local_5c8;
  undefined4 local_5c0;
  long *local_5b0;
  undefined8 local_5a8;
  uint local_5a0;
  int iStack_59c;
  uint uStack_598;
  int iStack_594;
  undefined5 local_590;
  undefined4 uStack_58b;
  undefined2 uStack_587;
  undefined1 uStack_585;
  uint uStack_584;
  long local_580;
  ulong local_578;
  long local_570;
  ulong uStack_568;
  long local_560;
  ulong local_558;
  undefined8 local_550;
  undefined8 uStack_548;
  undefined8 uStack_540;
  undefined8 uStack_538;
  undefined8 local_530;
  undefined8 uStack_528;
  undefined8 uStack_520;
  undefined8 uStack_518;
  undefined8 local_510;
  undefined8 uStack_508;
  undefined8 uStack_500;
  undefined8 uStack_4f8;
  undefined8 local_4f0;
  undefined8 uStack_4e8;
  undefined8 uStack_4e0;
  undefined8 uStack_4d8;
  undefined8 local_4d0;
  undefined8 uStack_4c8;
  undefined8 uStack_4c0;
  undefined8 uStack_4b8;
  undefined8 local_4b0;
  undefined8 uStack_4a8;
  undefined8 uStack_4a0;
  undefined8 uStack_498;
  undefined8 local_490;
  undefined8 uStack_488;
  undefined8 uStack_480;
  undefined8 uStack_478;
  undefined8 local_470;
  undefined8 uStack_468;
  undefined8 uStack_460;
  undefined8 uStack_458;
  COutArchive aCStack_450 [40];
  undefined8 local_428;
  undefined4 local_420;
  undefined8 local_410;
  undefined8 local_400;
  long *local_3e8;
  ISequentialOutStream *local_3e0;
  CLocalProgress *local_3d8;
  ulonglong local_3d0;
  long local_3c8;
  ulong local_3c0;
  void *local_3b8;
  ulong local_3b0;
  void *local_3a8;
  long *local_3a0;
  long *local_398;
  long *local_390;
  long *local_388;
  uint local_380;
  void *local_378;
  undefined4 local_370;
  void *local_368;
  undefined4 local_360;
  uint local_358;
  undefined1 auStack_300 [152];
  IInStream aIStack_268 [144];
  byte local_1d8;
  uint local_1d4;
  IInStream *local_1d0;
  long local_1c8;
  undefined8 local_1b8;
  CDbEx *local_1b0;
  uint local_1a8;
  bool *local_1a0;
  undefined4 local_190 [32];
  undefined4 local_110 [36];
  ulonglong local_80;
  long local_78;
  
  local_78 = *(long *)PTR____stack_chk_guard_100180c30;
  uVar44 = *(ulong *)(param_6 + 0x18);
  uVar4 = uVar44;
  if (uVar44 < 2) {
    uVar4 = 1;
  }
  local_390 = (long *)0x0;
  (*(code *)**(undefined8 **)param_5)(param_5,&_IID_IArchiveUpdateCallbackFile,&local_390);
  local_398 = (long *)0x0;
  (*(code *)**(undefined8 **)param_5)(param_5,&_IID_IArchiveExtractCallbackMessage2,&local_398);
  local_3a0 = (long *)0x0;
  local_388 = (long *)0x0;
  (*(code *)**(undefined8 **)param_4)(param_4,&_IID_IOutStream,&local_388);
  if (local_388 == (long *)0x0) {
    uVar22 = 0x80004001;
    goto LAB_1000a65ac;
  }
  uVar43 = 0;
  if ((param_2 != (CDbEx *)0x0) && (((byte)param_6[0x2a] & 1) == 0)) {
    uVar43 = *(ulonglong *)(param_2 + 0x168);
  }
  (*(code *)**(undefined8 **)param_4)(param_4,&_IID_IStreamSetRestriction,&local_3a0);
  if (local_3a0 == (long *)0x0) {
LAB_1000a430c:
    if (local_388 != (long *)0x0) {
      (**(code **)(*local_388 + 0x10))();
      local_388 = (long *)0x0;
    }
    if (uVar43 != 0) {
      uVar22 = (**(code **)(*(long *)param_1 + 0x20))(param_1,0,0,0);
      if ((int)uVar22 == 0) {
        uVar22 = NCompress::CopyStream_ExactSize
                           ((ISequentialInStream *)param_1,param_4,uVar43,
                            (ICompressProgressInfo *)0x0);
      }
      bVar14 = (int)uVar22 == 0;
      goto LAB_1000a436c;
    }
    uVar22 = 0;
  }
  else {
    local_5a0 = 0;
    iStack_59c = 0;
    uVar22 = (**(code **)(*local_388 + 0x20))(local_388,0,1,&local_5a0);
    if ((int)uVar22 == 0) {
      lVar34 = CONCAT44(iStack_59c,local_5a0) + uVar43;
      lVar35 = 0;
      if (local_388 != (long *)0x0) {
        lVar35 = lVar34;
      }
      lVar3 = 0;
      if (local_388 != (long *)0x0) {
        lVar3 = lVar34 + 0x20;
      }
      uVar22 = (**(code **)(*local_3a0 + 0x18))(local_3a0,lVar35,lVar3);
      if ((int)uVar22 == 0) goto LAB_1000a430c;
    }
    bVar14 = false;
LAB_1000a436c:
    if (local_388 != (long *)0x0) {
      (**(code **)(*local_388 + 0x10))();
    }
    if (!bVar14) goto LAB_1000a65ac;
  }
  local_3a8 = (void *)0x0;
  local_3b0 = 0;
  local_3b8 = (void *)0x0;
  local_3c0 = 0;
  local_3c8 = 0;
  if (param_6[0x10] == (CUpdateOptions)0x1) {
    uVar18 = *(uint *)(*(undefined8 **)param_6 + 1);
    uVar30 = (ulong)uVar18;
    if (uVar18 != 0) {
      plVar45 = (long *)**(undefined8 **)param_6;
      do {
        if (*(ulong *)(*plVar45 + 0x10) >> 0x20 == 0) {
          bVar14 = false;
          uVar18 = (uint)*(ulong *)(*plVar45 + 0x10);
          if ((int)uVar18 < 0x303011b) {
            if ((int)uVar18 < 0x20302) {
              if (uVar18 < 0xc && (1 << (ulong)(uVar18 & 0x1f) & 0xc08U) != 0) goto LAB_1000a44c0;
            }
            else if ((uVar18 == 0x20302 || uVar18 == 0x20304) || uVar18 == 0x3030103)
            goto LAB_1000a44c0;
          }
          else if ((int)uVar18 < 0x3030501) {
            if ((uVar18 == 0x303011b || uVar18 == 0x3030205) || uVar18 == 0x3030401)
            goto LAB_1000a44c0;
          }
          else if ((uVar18 == 0x3030501 || uVar18 == 0x3030701) || uVar18 == 0x3030805)
          goto LAB_1000a44c0;
        }
        uVar30 = uVar30 - 1;
        plVar45 = plVar45 + 1;
      } while (uVar30 != 0);
    }
    bVar14 = true;
  }
  else {
    bVar14 = false;
  }
LAB_1000a44c0:
  uVar18 = (uint)uVar22;
  if (param_2 == (CDbEx *)0x0) {
LAB_1000a4918:
    bVar48 = 0;
    bVar41 = false;
    local_7a8 = 0;
    local_7a0 = 0;
  }
  else {
    CObjArray<int>::Alloc((CObjArray<int> *)&local_3a8,(ulong)*(uint *)(param_2 + 0x90));
    if (*(int *)(param_2 + 0x90) != 0) {
      uVar22 = 0;
      do {
        *(undefined4 *)((long)local_3a8 + uVar22 * 4) = 0xffffffff;
        uVar22 = uVar22 + 1;
      } while (uVar22 < *(uint *)(param_2 + 0x90));
    }
    uVar22 = (ulong)*(uint *)(param_3 + 8);
    if (*(uint *)(param_3 + 8) != 0) {
      uVar30 = 0;
      lVar34 = *(long *)param_3;
      do {
        uVar17 = **(uint **)(lVar34 + uVar30 * 8);
        if (uVar17 != 0xffffffff) {
          *(int *)((long)local_3a8 + (ulong)uVar17 * 4) = (int)uVar30;
          uVar22 = (ulong)*(uint *)(param_3 + 8);
        }
        uVar30 = uVar30 + 1;
      } while (uVar30 < uVar22);
    }
    uVar22 = (ulong)*(uint *)(param_2 + 4);
    if (*(uint *)(param_2 + 4) == 0) goto LAB_1000a4918;
    uVar30 = 0;
    local_7a0 = 0;
    local_7a8 = 0;
    bVar41 = false;
    bVar48 = 0;
    do {
      uVar17 = *(uint *)(*(long *)(param_2 + 0x30) + uVar30 * 4);
      if (uVar17 != 0) {
        uVar19 = *(uint *)(*(long *)(param_2 + 0x198) + uVar30 * 4);
        uVar39 = (ulong)uVar19;
        uVar31 = *(uint *)(param_2 + 0x90);
        uVar16 = uVar19;
        if (uVar19 <= uVar31) {
          uVar16 = uVar31;
        }
        if (uVar31 <= uVar19) {
LAB_1000a4c54:
          uVar22 = 0x80004005;
          goto LAB_1000a658c;
        }
        uVar47 = 0;
        uVar19 = 0;
        uVar31 = 0;
        lVar34 = uVar16 - uVar39;
        puVar32 = (uint *)((long)local_3a8 + uVar39 * 4);
        plVar45 = (long *)(*(long *)(param_2 + 0x88) + uVar39 * 0x10);
        while( true ) {
          if (*(char *)((long)plVar45 + 0xc) == '\x01') {
            uVar31 = uVar31 + 1;
            if ((-1 < (int)*puVar32) &&
               ((*(byte *)(*(long *)(*(long *)param_3 + (ulong)*puVar32 * 8) + 0x3c) & 1) == 0)) {
              uVar19 = uVar19 + 1;
              uVar47 = *plVar45 + uVar47;
            }
          }
          if (uVar17 <= uVar31) break;
          puVar32 = puVar32 + 1;
          plVar45 = plVar45 + 2;
          lVar34 = lVar34 + -1;
          if (lVar34 == 0) goto LAB_1000a4c54;
        }
        if (uVar19 == 0) goto LAB_1000a4908;
        local_388 = (long *)0x0;
        local_380 = 0;
        local_378 = (void *)0x0;
        local_370 = 0;
        local_368 = (void *)0x0;
        local_360 = 0;
        CFolders::ParseFolderInfo((CFolders *)param_2,(uint)uVar30,(CFolder *)&local_388);
        local_358 = (uint)*(byte *)(*(long *)(param_2 + 0x50) + uVar30);
        if (local_380 == 0) {
          bVar12 = bVar14;
          if (uVar19 == uVar17) {
            bVar12 = true;
          }
          iStack_594 = (uint)iStack_594._1_3_ << 8;
          if (bVar12) {
            bVar12 = false;
            goto LAB_1000a46e8;
          }
          bVar12 = false;
LAB_1000a4788:
          uStack_598 = 0;
          iStack_59c = 0;
          local_5a0 = 0;
          bVar13 = false;
        }
        else {
          lVar34 = 0;
          lVar35 = (ulong)local_380 * 0x20 + -0x20;
          do {
            bVar12 = *(long *)((long)local_388 + lVar34) == 0x6f10701;
            bVar13 = lVar35 != lVar34;
            lVar34 = lVar34 + 0x20;
          } while (!bVar12 && bVar13);
          lVar34 = 0;
          do {
            plVar45 = (long *)((long)local_388 + lVar34);
            bVar13 = lVar35 != lVar34;
            lVar34 = lVar34 + 0x20;
          } while (*plVar45 != 0x6f10701 && bVar13);
          bVar13 = bVar14;
          if (uVar19 == uVar17) {
            bVar13 = true;
          }
          iStack_594 = CONCAT31(iStack_594._1_3_,*plVar45 == 0x6f10701);
          if (!bVar13) goto LAB_1000a4788;
LAB_1000a46e8:
          bVar13 = uVar19 == uVar17;
          uStack_598 = 0;
          iStack_59c = 0;
          local_5a0 = 0;
          puVar2 = (ulong *)(local_388 + (ulong)*(byte *)(*(long *)(param_2 + 0x50) + uVar30) * 4);
          uVar22 = *puVar2;
          if ((long)uVar22 < 0x3030205) {
            if (0x3030102 < (long)uVar22) {
              if (uVar22 != 0x3030103) {
                uVar17 = 0x11b;
                goto LAB_1000a47bc;
              }
              goto LAB_1000a47c8;
            }
            if (uVar22 - 10 < 2) goto LAB_1000a47c8;
            if ((uVar22 == 3) && (puVar2[2] == 1)) {
              iStack_59c = *(byte *)puVar2[1] + 1;
              local_5a0 = 3;
            }
          }
          else {
            if ((long)uVar22 < 0x3030501) {
              if (uVar22 != 0x3030205) {
                uVar17 = 0x401;
                goto LAB_1000a47bc;
              }
            }
            else if ((uVar22 != 0x3030501) && (uVar22 != 0x3030701)) {
              uVar17 = 0x805;
LAB_1000a47bc:
              if (uVar22 != (uVar17 | 0x3030000)) goto LAB_1000a4810;
            }
LAB_1000a47c8:
            local_5a0 = 0x3030103;
            if (uVar22 != 0x303011b) {
              local_5a0 = (uint)uVar22;
            }
            CFilterMode::SetDelta((CFilterMode *)&local_5a0);
            if (((local_5a0 & 0xfffffffe) == 10) && (puVar2[2] == 4)) {
              uStack_598 = *(uint *)puVar2[1];
            }
          }
        }
LAB_1000a4810:
        uVar16 = GetGroup((CRecordVector *)&local_3b8,(CFilterMode2 *)&local_5a0);
        uVar17 = (uint)local_3c0;
        while (uVar17 <= uVar16) {
          CRecordVector<unsigned_long_long>::ReserveOnePosition
                    ((CRecordVector<unsigned_long_long> *)&local_3c8);
          puVar23 = operator_new(0x20);
          puVar23[1] = 0;
          *puVar23 = 0;
          puVar23[3] = 0;
          puVar23[2] = 0;
          uVar22 = local_3c0 & 0xffffffff;
          uVar17 = (uint)local_3c0 + 1;
          local_3c0 = CONCAT44(local_3c0._4_4_,uVar17);
          *(undefined8 **)(local_3c8 + uVar22 * 8) = puVar23;
        }
        lVar34 = *(long *)(local_3c8 + (ulong)uVar16 * 8);
        CRecordVector<NArchive::NCom::CRef>::ReserveOnePosition
                  ((CRecordVector<NArchive::NCom::CRef> *)(lVar34 + 0x10));
        uVar17 = *(uint *)(lVar34 + 0x18);
        *(uint *)(lVar34 + 0x18) = uVar17 + 1;
        *(ulong *)(*(long *)(lVar34 + 0x10) + (ulong)uVar17 * 8) = uVar30 + ((ulong)uVar19 << 0x20);
        if (bVar13) {
          puVar32 = (uint *)(*(long *)(param_2 + 0x48) + uVar30 * 4);
          uVar47 = *(long *)(*(long *)(param_2 + 8) + (ulong)puVar32[1] * 8) -
                   *(long *)(*(long *)(param_2 + 8) + (ulong)*puVar32 * 8);
        }
        else {
          if (local_7a8 <= uVar47) {
            local_7a8 = uVar47;
          }
          bVar41 = (bool)(bVar12 | bVar41);
          bVar48 = 1;
        }
        if (local_368 != (void *)0x0) {
          operator_delete__(local_368);
        }
        if (local_378 != (void *)0x0) {
          operator_delete__(local_378);
        }
        local_7a0 = uVar47 + local_7a0;
        CObjArray2<NArchive::N7z::CCoderInfo>::~CObjArray2
                  ((CObjArray2<NArchive::N7z::CCoderInfo> *)&local_388);
        uVar22 = (ulong)*(uint *)(param_2 + 4);
      }
LAB_1000a4908:
      uVar30 = uVar30 + 1;
    } while (uVar30 < uVar22);
  }
  local_3d0 = 0;
  uVar17 = *(uint *)(param_3 + 8);
  if (uVar17 == 0) {
LAB_1000a4c68:
    uVar22 = (**(code **)(*(long *)param_5 + 0x18))(param_5);
    if ((int)uVar22 == 0) {
      if (local_3d0 < local_7a8) goto LAB_1000a49d0;
      goto LAB_1000a49d4;
    }
  }
  else {
    bVar12 = false;
    uVar30 = 0;
    uVar22 = 0;
    do {
      while( true ) {
        lVar34 = *(long *)(*(long *)param_3 + uVar22 * 8);
        if (*(char *)(lVar34 + 0x3c) == '\x01') break;
LAB_1000a49bc:
        bVar13 = (ulong)uVar17 - 1 == uVar22;
        uVar22 = uVar22 + 1;
        if (bVar13) {
          if (!bVar12) goto LAB_1000a4c68;
          goto LAB_1000a49cc;
        }
      }
      uVar39 = *(ulong *)(lVar34 + 0x20);
      if (uVar39 != 0xffffffffffffffff) {
        local_7a0 = uVar39 + local_7a0;
        if (uVar44 < 2 || *(long *)(param_6 + 0x20) == 0) {
          if (uVar39 <= uVar30) goto LAB_1000a49bc;
        }
        else {
          uVar39 = uVar39 + uVar30;
        }
        uVar30 = uVar39;
        local_3d0 = uVar30;
        goto LAB_1000a49bc;
      }
      uVar22 = uVar22 + 1;
      bVar12 = true;
    } while (uVar17 != uVar22);
LAB_1000a49cc:
    local_7a8 = 0xffffffffffffffff;
LAB_1000a49d0:
    local_3d0 = local_7a8;
LAB_1000a49d4:
    CMyComPtr2_Create<ICompressProgressInfo,CLocalProgress>::CMyComPtr2_Create
              ((CMyComPtr2_Create<ICompressProgressInfo,CLocalProgress> *)&local_3d8);
    CLocalProgress::Init(local_3d8,(IProgress *)param_5,true);
    local_190[0] = 0;
    local_110[0] = 0;
    CThreadDecoder::CThreadDecoder((CThreadDecoder *)&local_388,(bool)param_6[0x2b]);
    if (((byte)param_6[0x2b] & bVar48) == 0) {
LAB_1000a4a2c:
      plVar45 = local_390;
      uStack_598 = 0;
      iStack_594 = 0;
      local_5a0 = 0;
      iStack_59c = 0;
      uStack_587 = 0;
      uStack_585 = 0;
      uStack_584 = uStack_584 & 0xffffff00;
      local_590 = 0;
      uStack_58b = 0;
      uVar17 = 5;
      if (-1 < (int)*(uint *)(param_6 + 0x14)) {
        uVar17 = *(uint *)(param_6 + 0x14);
      }
      if (uVar17 != 0) {
        if (local_390 != (long *)0x0) {
          (**(code **)(*local_390 + 8))(local_390);
          if ((long *)CONCAT44(iStack_59c,local_5a0) != (long *)0x0) {
            (**(code **)(*(long *)CONCAT44(iStack_59c,local_5a0) + 0x10))();
          }
        }
        local_5a0 = (uint)plVar45;
        iStack_59c = (int)((ulong)plVar45 >> 0x20);
        uStack_58b = CONCAT13(1,(undefined3)uStack_58b);
        if (((4 < (int)uVar17) && (uStack_587 = 0x101, 6 < uVar17)) && (uStack_585 = 1, 8 < uVar17))
        {
          uStack_584 = CONCAT31(uStack_584._1_3_,1);
        }
      }
      uVar44 = (ulong)*(uint *)(param_3 + 8);
      if (*(uint *)(param_3 + 8) != 0) {
        uVar22 = 0;
        lVar34 = *(long *)param_6;
        do {
          pCVar29 = *(CUpdateItem **)(*(long *)param_3 + uVar22 * 8);
          if (((pCVar29[0x3c] == (CUpdateItem)0x1) && (((byte)pCVar29[0x3f] & 1) == 0)) &&
             ((((byte)pCVar29[0x3e] & 1) == 0 && (*(long *)(pCVar29 + 0x20) != 0)))) {
            uStack_6f8 = 0;
            uStack_6f4 = uStack_6f4 & 0xffffff00;
            local_700 = 0;
            uStack_6fb = 0;
            if (bVar14) {
              CAnalysis::GetFilterGroup
                        ((CAnalysis *)&local_5a0,(uint)uVar22,pCVar29,(CFilterMode *)&local_700);
            }
            uStack_6f4 = CONCAT31(uStack_6f4._1_3_,*(undefined1 *)(lVar34 + 0x22));
            uVar16 = GetGroup((CRecordVector *)&local_3b8,(CFilterMode2 *)&local_700);
            uVar17 = (uint)local_3c0;
            while (uVar17 <= uVar16) {
              CRecordVector<unsigned_long_long>::ReserveOnePosition
                        ((CRecordVector<unsigned_long_long> *)&local_3c8);
              puVar23 = operator_new(0x20);
              puVar23[1] = 0;
              *puVar23 = 0;
              puVar23[3] = 0;
              puVar23[2] = 0;
              uVar44 = local_3c0 & 0xffffffff;
              uVar17 = (uint)local_3c0 + 1;
              local_3c0 = CONCAT44(local_3c0._4_4_,uVar17);
              *(undefined8 **)(local_3c8 + uVar44 * 8) = puVar23;
            }
            this_01 = *(CRecordVector<int> **)(local_3c8 + (ulong)uVar16 * 8);
            CRecordVector<int>::ReserveOnePosition(this_01);
            uVar17 = *(uint *)(this_01 + 8);
            *(uint *)(this_01 + 8) = uVar17 + 1;
            *(uint *)(*(long *)this_01 + (ulong)uVar17 * 4) = (uint)uVar22;
            uVar44 = (ulong)*(uint *)(param_3 + 8);
          }
          uVar22 = uVar22 + 1;
        } while (uVar22 < uVar44);
      }
      if ((void *)CONCAT44(iStack_594,uStack_598) != (void *)0x0) {
        operator_delete__((void *)CONCAT44(iStack_594,uStack_598));
      }
      if ((long *)CONCAT44(iStack_59c,local_5a0) != (long *)0x0) {
        (**(code **)(*(long *)CONCAT44(iStack_59c,local_5a0) + 0x10))();
      }
      if (bVar41) {
        pbVar24 = operator_new(0x20);
        pbVar24[8] = false;
        pbVar24[9] = false;
        pbVar24[10] = false;
        pbVar24[0xb] = false;
        *(undefined ***)pbVar24 = &PTR_QueryInterface_100177810;
        ::UString::UString((UString *)(pbVar24 + 0x10));
        (**(code **)(*(long *)pbVar24 + 8))(pbVar24);
        (**(code **)(*(long *)pbVar24 + 8))(pbVar24);
        if (local_1a0 != (bool *)0x0) {
          (**(code **)(*(long *)local_1a0 + 0x10))();
        }
        local_1a0 = pbVar24;
        if (*(char *)(*(long *)param_6 + 0x22) == '\x01') {
          ::UString::operator=((UString *)(pbVar24 + 0x10),(UString *)(*(long *)param_6 + 0x30));
          goto LAB_1000a4ca8;
        }
        local_5a0 = 0;
        iStack_59c = 0;
        (*(code *)**(undefined8 **)param_5)(param_5,&_IID_ICryptoGetTextPassword,&local_5a0);
        plVar45 = (long *)CONCAT44(iStack_59c,local_5a0);
        if (plVar45 == (long *)0x0) {
          uVar22 = 0x80004001;
        }
        else {
          local_700 = 0;
          uStack_6fb = 0;
          uVar22 = (**(code **)(*plVar45 + 0x18))(plVar45,&local_700);
          pwVar46 = (wchar_t *)CONCAT35(uStack_6fb,local_700);
          if (((int)uVar22 == 0) && (pwVar46 != (wchar_t *)0x0)) {
            ::UString::operator=((UString *)(pbVar24 + 0x10),pwVar46);
            pwVar46 = (wchar_t *)CONCAT35(uStack_6fb,local_700);
          }
          _SysFreeString(pwVar46);
          if ((long *)CONCAT44(iStack_59c,local_5a0) != (long *)0x0) {
            (**(code **)(*(long *)CONCAT44(iStack_59c,local_5a0) + 0x10))();
          }
          if ((int)uVar22 == 0) goto LAB_1000a4ca8;
        }
      }
      else {
        pbVar24 = (bool *)0x0;
LAB_1000a4ca8:
        local_428 = 0;
        local_420 = 0;
        local_410 = 0;
        local_400 = 0;
        local_3e0 = (ISequentialOutStream *)0x0;
        local_3e8 = (long *)0x0;
        uStack_468 = 0;
        local_470 = 0;
        uStack_458 = 0;
        uStack_460 = 0;
        uStack_488 = 0;
        local_490 = 0;
        uStack_478 = 0;
        uStack_480 = 0;
        uStack_4a8 = 0;
        local_4b0 = 0;
        uStack_498 = 0;
        uStack_4a0 = 0;
        uStack_4c8 = 0;
        local_4d0 = 0;
        uStack_4b8 = 0;
        uStack_4c0 = 0;
        uStack_4e8 = 0;
        local_4f0 = 0;
        uStack_4d8 = 0;
        uStack_4e0 = 0;
        uStack_508 = 0;
        local_510 = 0;
        uStack_4f8 = 0;
        uStack_500 = 0;
        uStack_528 = 0;
        local_530 = 0;
        uStack_518 = 0;
        uStack_520 = 0;
        uStack_548 = 0;
        local_550 = 0;
        uStack_538 = 0;
        uStack_540 = 0;
        uStack_568 = 0;
        local_570 = 0;
        local_558 = 0;
        local_560 = 0;
        uStack_587 = 0;
        uStack_585 = 0;
        uStack_584 = 0;
        local_590 = 0;
        uStack_58b = 0;
        local_578 = 0;
        local_580 = 0;
        uStack_598 = 0;
        iStack_594 = 0;
        local_5a0 = 0;
        iStack_59c = 0;
        uVar22 = COutArchive::Create_and_WriteStartPrefix(aCStack_450,param_4);
        uVar17 = (uint)uVar22;
        if (uVar17 != 0) {
          uVar18 = uVar17;
        }
        if (uVar17 == 0) {
          local_5f0 = 0;
          local_5f8 = (long *)0x0;
          uVar44 = (ulong)*(uint *)(param_3 + 8);
          if (*(uint *)(param_3 + 8) != 0) {
            uVar22 = 0;
            do {
              puVar32 = *(uint **)(*(long *)param_3 + uVar22 * 8);
              if ((char)puVar32[0xf] == '\x01') {
                if ((((*(byte *)((long)puVar32 + 0x3f) & 1) != 0) ||
                    ((*(byte *)((long)puVar32 + 0x3e) & 1) != 0)) || (*(long *)(puVar32 + 8) == 0))
                goto LAB_1000a4d74;
              }
              else if ((*puVar32 == 0xffffffff) ||
                      ((*(byte *)(*(long *)(param_2 + 0x88) + (ulong)*puVar32 * 0x10 + 0xc) & 1) ==
                       0)) {
LAB_1000a4d74:
                CRecordVector<int>::ReserveOnePosition((CRecordVector<int> *)&local_5f8);
                uVar44 = local_5f0 & 0xffffffff;
                local_5f0 = CONCAT44(local_5f0._4_4_,(int)local_5f0 + 1);
                *(int *)((long)local_5f8 + uVar44 * 4) = (int)uVar22;
                uVar44 = (ulong)*(uint *)(param_3 + 8);
              }
              uVar22 = uVar22 + 1;
            } while (uVar22 < uVar44);
          }
          CRecordVector<unsigned_int>::Sort
                    ((CRecordVector<unsigned_int> *)&local_5f8,CompareEmptyItems,param_3);
          if ((int)local_5f0 != 0) {
            uVar44 = 0;
            do {
              puVar32 = *(uint **)(*(long *)param_3 +
                                  (ulong)*(uint *)((long)local_5f8 + uVar44 * 4) * 8);
              ::UString::UString((UString *)&local_5b0);
              uVar22 = uStack_748;
              if (*(char *)((long)puVar32 + 0x3d) == '\x01') {
                local_6e0 = puVar32[0xe];
                local_6d8 = (undefined1)puVar32[0x10];
                local_6dc = *(undefined1 *)((long)puVar32 + 0x41);
                uStack_6f8 = (undefined4)*(undefined8 *)(puVar32 + 4);
                uStack_6f4 = (uint)((ulong)*(undefined8 *)(puVar32 + 4) >> 0x20);
                local_700 = (undefined5)*(undefined8 *)(puVar32 + 2);
                uStack_6fb = (undefined3)((ulong)*(undefined8 *)(puVar32 + 2) >> 0x28);
                local_6db = *(undefined2 *)((long)puVar32 + 0x42);
                local_6f0 = *(undefined8 *)(puVar32 + 6);
                local_6d7 = *(byte *)((long)puVar32 + 0x3e);
                local_6d9 = 0;
                local_750 = *(void **)(puVar32 + 8);
                uStack_748._0_5_ =
                     CONCAT14(((*(byte *)((long)puVar32 + 0x3f) | local_6d7) & 1) == 0 &&
                              local_750 != (void *)0x0,(int)uStack_748);
                uVar7 = CONCAT15(*(byte *)((long)puVar32 + 0x3f),(undefined5)uStack_748);
                uStack_748._7_1_ = SUB81(uVar22,7);
                uStack_748._0_7_ = (uint7)uVar7;
                ::UString::operator=((UString *)&local_5b0,(UString *)(puVar32 + 10));
              }
              else {
                GetFile((CDatabase *)param_2,*puVar32,(CFileItem *)&local_750,
                        (CFileItem2 *)&local_700);
                CDatabase::GetPath((CDatabase *)param_2,*puVar32,(UString *)&local_5b0);
              }
              CArchiveDatabaseOut::AddFile
                        ((CArchiveDatabaseOut *)&local_5a0,(CFileItem *)&local_750,
                         (CFileItem2 *)&local_700,(UString *)&local_5b0);
              if (local_5b0 != (long *)0x0) {
                operator_delete__(local_5b0);
              }
              uVar44 = uVar44 + 1;
            } while (uVar44 < (local_5f0 & 0xffffffff));
          }
          if (local_5f8 != (long *)0x0) {
            operator_delete__(local_5f8);
          }
          *(long *)(local_3d8 + 0x20) = 0;
          if ((int)local_3b0 != 0) {
            uVar44 = 0;
            puVar36 = (undefined4 *)((long)local_3b8 + 0x10);
            do {
              *puVar36 = (int)uVar44;
              uVar44 = uVar44 + 1;
              puVar36 = puVar36 + 5;
            } while ((local_3b0 & 0xffffffff) != uVar44);
          }
          CRecordVector<NArchive::N7z::CFilterMode2>::Sort2
                    ((CRecordVector<NArchive::N7z::CFilterMode2> *)&local_3b8);
          puVar8 = PTR_AddRef_100177288;
          if ((int)local_3b0 != 0) {
            local_7d8 = 0;
            uVar44 = (ulong)uVar18;
LAB_1000a4f1c:
            pvVar28 = local_3b8;
            CCompressionMethodMode::CCompressionMethodMode
                      ((CCompressionMethodMode *)&local_5f8,*(CCompressionMethodMode **)param_6);
            puVar32 = (uint *)((long)pvVar28 + local_7d8 * 0x14);
            if (local_5d7 != '\x01') {
              uVar18 = *puVar32;
              if (uVar18 != 0) {
                if ((((byte)param_6[0x11] & (byte)param_6[0x2b] & 1) != 0) &&
                   (uVar18 == 0x303011b || uVar18 == 0x3030103)) {
                  uVar17 = 0;
                  uVar16 = *(uint *)(param_6 + 0x40);
                  do {
                    if (uVar17 == uVar16) {
                      bVar14 = true;
                      goto LAB_1000a506c;
                    }
                    uVar19 = uVar17 + uVar16 >> 1;
                    uVar31 = *(uint *)(*(long *)(param_6 + 0x38) + (ulong)uVar19 * 4);
                    if (uVar31 < 0x303011c) {
                      uVar17 = uVar19 + 1;
                      uVar19 = uVar16;
                    }
                    uVar16 = uVar19;
                  } while (uVar31 != 0x303011b);
                }
                uVar17 = 0;
                uVar16 = *(uint *)(param_6 + 0x40);
LAB_1000a4ff0:
                if (uVar17 != uVar16) goto code_r0x0001000a4ff8;
                bVar14 = false;
LAB_1000a506c:
                this = (CProps *)
                       CObjectVector<NArchive::N7z::CMethodFull>::InsertNew
                                 ((CObjectVector<NArchive::N7z::CMethodFull> *)&local_5f8,0);
                uVar22 = (ulong)local_5e0;
                if (local_5e0 != 0) {
                  piVar33 = (int *)(local_5e8 + 8);
                  do {
                    *piVar33 = *piVar33 + 1;
                    piVar33[-2] = piVar33[-2] + 1;
                    piVar33 = piVar33 + 3;
                    uVar22 = uVar22 - 1;
                  } while (uVar22 != 0);
                }
                if (bVar14) {
                  *(undefined8 *)(this + 0x10) = 0x303011b;
                  *(undefined4 *)(this + 0x18) = 4;
                  goto LAB_1000a50c0;
                }
                uVar18 = *puVar32;
                *(ulong *)(this + 0x10) = (ulong)uVar18;
                *(undefined4 *)(this + 0x18) = 1;
                if (uVar18 - 10 < 2) {
                  lVar34 = 8;
LAB_1000a6234:
                  CProps::AddProp32(this,0,*(uint *)((long)puVar32 + lVar34));
                }
                else if (uVar18 == 3) {
                  lVar34 = 4;
                  goto LAB_1000a6234;
                }
                if (local_5e0 == 0) {
                  uVar22 = 1;
                  goto LAB_1000a6274;
                }
                uVar22 = AddBondForFilter((CCompressionMethodMode *)&local_5f8);
                if ((int)uVar22 == 0) {
                  uVar22 = (ulong)*(uint *)(local_5e8 + (ulong)local_5e0 * 0xc + -4);
                  goto LAB_1000a6274;
                }
                goto LAB_1000a6504;
              }
              goto LAB_1000a50d0;
            }
            if (*(long *)(*local_5f8 + 0x10) == 0x303011b) {
LAB_1000a50c0:
              uVar22 = AddBcj2Methods((CCompressionMethodMode *)&local_5f8);
LAB_1000a50c8:
              if ((int)uVar22 == 0) goto LAB_1000a50d0;
            }
            else {
              if (*(int *)(*local_5f8 + 0x18) == 1) {
                if (local_5e0 == 0) goto LAB_1000a50d0;
                uVar22 = AddBondForFilter((CCompressionMethodMode *)&local_5f8);
                goto LAB_1000a50c8;
              }
              uVar22 = 0x80004001;
            }
LAB_1000a6504:
            CCompressionMethodMode::~CCompressionMethodMode((CCompressionMethodMode *)&local_5f8);
            goto LAB_1000a650c;
          }
LAB_1000a640c:
          uVar22 = CLocalProgress::SetCur(local_3d8);
          if ((int)uVar22 == 0) {
            uVar22 = 0x80004005;
            if (((uint)local_578 == (uint)uStack_528) && (uStack_598 <= (uint)uStack_528)) {
              if ((uStack_598 != 0) && (uStack_598 < (uint)uStack_528)) {
                CUInt32DefVector::SetItem
                          ((CUInt32DefVector *)&local_5a0,(uint)uStack_528 - 1,false,0);
              }
              CObjectVector<NArchive::N7z::CUpdateItem>::ClearAndFree
                        ((CObjectVector<NArchive::N7z::CUpdateItem> *)param_3);
              CArchiveDatabaseOut::ReserveDown((CArchiveDatabaseOut *)&local_5a0);
              if ((((local_390 == (long *)0x0) ||
                   (uVar22 = (**(code **)(*local_390 + 0x20))(local_390,0,0xffffffff,7),
                   (int)uVar22 == 0)) &&
                  (uVar22 = COutArchive::WriteDatabase
                                      (aCStack_450,(CArchiveDatabaseOut *)&local_5a0,
                                       *(CCompressionMethodMode **)(param_6 + 8),
                                       (CHeaderOptions *)(param_6 + 0x30)), (int)uVar22 == 0)) &&
                 ((local_3a0 == (long *)0x0 ||
                  (uVar22 = (**(code **)(*local_3a0 + 0x18))(local_3a0,0,0), (int)uVar22 == 0)))) {
                uVar22 = 0;
              }
            }
          }
        }
LAB_1000a650c:
        CArchiveDatabaseOut::~CArchiveDatabaseOut((CArchiveDatabaseOut *)&local_5a0);
        if (local_3e0 != (ISequentialOutStream *)0x0) {
          (**(code **)(*(long *)local_3e0 + 0x10))();
        }
        if (local_3e8 != (long *)0x0) {
          (**(code **)(*local_3e8 + 0x10))();
        }
        COutBuffer::Free((COutBuffer *)&local_428);
        if (pbVar24 == (bool *)0x0) goto LAB_1000a6560;
      }
      (**(code **)(*(long *)pbVar24 + 0x10))(pbVar24);
    }
    else {
      uVar16 = CVirtThread::Create((CVirtThread *)&local_388);
      uVar17 = uVar16;
      if (0 < (int)uVar16) {
        uVar17 = uVar16 & 0xffff | 0x88000000;
      }
      uVar22 = (ulong)uVar17;
      if (uVar16 == 0) goto LAB_1000a4a2c;
    }
LAB_1000a6560:
    CThreadDecoder::~CThreadDecoder((CThreadDecoder *)&local_388);
    _Semaphore_Close(local_110);
    _Event_Close(local_190);
    (**(code **)(*(long *)local_3d8 + 0x10))();
  }
LAB_1000a658c:
  CObjectVector<NArchive::NApfs::CKeyValPair>::~CObjectVector
            ((CObjectVector<NArchive::NApfs::CKeyValPair> *)&local_3c8);
  if (local_3b8 != (void *)0x0) {
    operator_delete__(local_3b8);
  }
  if (local_3a8 != (void *)0x0) {
    operator_delete__(local_3a8);
  }
LAB_1000a65ac:
  if (local_3a0 != (long *)0x0) {
    (**(code **)(*local_3a0 + 0x10))();
  }
  if (local_398 != (long *)0x0) {
    (**(code **)(*local_398 + 0x10))();
  }
  if (local_390 != (long *)0x0) {
    (**(code **)(*local_390 + 0x10))();
  }
  if (*(long *)PTR____stack_chk_guard_100180c30 != local_78) {
                    /* WARNING: Subroutine does not return */
    ___stack_chk_fail();
  }
  return uVar22;
code_r0x0001000a4ff8:
  uVar19 = uVar17 + uVar16 >> 1;
  uVar31 = *(uint *)(*(long *)(param_6 + 0x38) + (ulong)uVar19 * 4);
  if (uVar31 <= uVar18) {
    uVar17 = uVar19 + 1;
    uVar19 = uVar16;
  }
  uVar16 = uVar19;
  if (uVar18 == uVar31) goto code_r0x0001000a5014;
  goto LAB_1000a4ff0;
code_r0x0001000a5014:
  if (local_5e0 == 0) {
    uVar22 = 0;
LAB_1000a6274:
    if ((uVar22 < (local_5f0 & 0xffffffff)) && (uVar18 = puVar32[1], 0xffffffef < uVar18 - 0x11)) {
      if ((uVar18 & 0xf) == 0) {
        bVar41 = false;
        bVar14 = true;
        uVar18 = 4;
      }
      else if ((uVar18 & 7) == 0) {
        bVar41 = false;
        bVar14 = true;
        uVar18 = 3;
      }
      else if ((uVar18 & 3) == 0) {
        bVar14 = false;
        bVar41 = true;
        uVar18 = 2;
      }
      else {
        if ((uVar18 & 1) != 0) goto LAB_1000a50d0;
        bVar14 = false;
        uVar18 = 1;
        bVar41 = true;
      }
      this_03 = (CMethodProps *)local_5f8[uVar22];
      if (((*(long *)(this_03 + 0x10) == 0x30101) || (*(long *)(this_03 + 0x10) == 0x21)) &&
         (uVar22 = CMethodProps::Are_Lzma_Model_Props_Defined(this_03), (uVar22 & 1) == 0)) {
        if (*puVar32 == 3) {
          bVar14 = true;
        }
        if (bVar14) {
          CProps::AddProp32((CProps *)this_03,5,uVar18);
        }
        uVar17 = 3 - uVar18;
        if (!bVar41) {
          uVar17 = 0;
        }
        CProps::AddProp32((CProps *)this_03,6,uVar17);
        CProps::AddProp32((CProps *)this_03,7,uVar18);
      }
    }
  }
  else if ((int)local_5f0 != 0) {
    uVar22 = 0;
    do {
      puVar38 = (uint *)(local_5e8 + 8);
      uVar30 = (ulong)local_5e0;
      while (*puVar38 != uVar22) {
        uVar30 = uVar30 - 1;
        puVar38 = puVar38 + 3;
        if (uVar30 == 0) goto LAB_1000a6274;
      }
      uVar22 = uVar22 + 1;
    } while (uVar22 != (local_5f0 & 0xffffffff));
  }
LAB_1000a50d0:
  if ((char)puVar32[3] == '\x01') {
    if ((local_5d6 & 1) == 0) {
      if (pbVar24 != (bool *)0x0) {
        ::UString::operator=((UString *)&local_5c8,(UString *)(pbVar24 + 0x10));
      }
      local_5d6 = 1;
    }
  }
  else {
    local_5d6 = 0;
    local_5c0 = 0;
    *local_5c8 = 0;
  }
  CEncoder::CEncoder((CEncoder *)&local_700,(CCompressionMethodMode *)&local_5f8);
  plVar45 = *(long **)(local_3c8 + (ulong)puVar32[4] * 8);
  local_77c = (uint)uVar44;
  if ((int)plVar45[3] != 0) {
    uVar44 = 0;
    do {
      puVar32 = (uint *)(plVar45[2] + uVar44 * 8);
      uVar18 = *puVar32;
      puVar5 = (ulonglong *)(ulong)uVar18;
      uVar17 = *(uint *)(*(long *)(param_2 + 0x30) + (long)puVar5 * 4);
      if (puVar32[1] == uVar17) {
        if (local_390 == (long *)0x0) {
LAB_1000a51d8:
          pCVar10 = local_3d8;
          pIVar9 = local_3e0;
          puVar38 = (uint *)(*(long *)(param_2 + 0x48) + (long)puVar5 * 4);
          lVar34 = *(long *)(*(long *)(param_2 + 8) + (ulong)puVar38[1] * 8);
          lVar35 = *(long *)(*(long *)(param_2 + 8) + (ulong)*puVar38 * 8);
          uVar16 = (**(code **)(*(long *)param_1 + 0x20))
                             (param_1,*(long *)(param_2 + 0x178) + lVar35,0,0);
          if (uVar16 == 0) {
            uVar43 = lVar34 - lVar35;
            uVar16 = NCompress::CopyStream_ExactSize
                               ((ISequentialInStream *)param_1,pIVar9,uVar43,
                                (ICompressProgressInfo *)pCVar10);
            if (uVar16 == 0) {
              *(ulonglong *)(local_3d8 + 0x20) = *(long *)(local_3d8 + 0x20) + uVar43;
              uVar16 = (uint)uStack_528;
              pCVar25 = (CFolder *)
                        CObjectVector<NArchive::N7z::CFolder>::AddNew
                                  ((CObjectVector<NArchive::N7z::CFolder> *)&local_530);
              if ((uVar18 < *(uint *)(param_2 + 0x18)) &&
                 (*(char *)(*(long *)(param_2 + 0x10) + (long)puVar5) == '\x01')) {
                CUInt32DefVector::SetItem
                          ((CUInt32DefVector *)&local_5a0,uVar16,true,
                           *(uint *)(*(long *)(param_2 + 0x20) + (long)puVar5 * 4));
              }
              CFolders::ParseFolderInfo((CFolders *)param_2,uVar18,pCVar25);
              if (*(int *)(pCVar25 + 0x28) != 0) {
                uVar22 = 0;
                uVar16 = *(uint *)(*(long *)(param_2 + 0x48) + (long)puVar5 * 4);
                do {
                  lVar34 = *(long *)(*(long *)(param_2 + 8) + (ulong)(uVar16 + 1) * 8);
                  lVar35 = *(long *)(*(long *)(param_2 + 8) + (ulong)uVar16 * 8);
                  CRecordVector<unsigned_long_long>::ReserveOnePosition
                            ((CRecordVector<unsigned_long_long> *)&local_560);
                  uVar30 = local_558 & 0xffffffff;
                  local_558 = CONCAT44(local_558._4_4_,(uint)local_558 + 1);
                  *(long *)(local_560 + uVar30 * 8) = lVar34 - lVar35;
                  uVar22 = uVar22 + 1;
                  uVar16 = uVar16 + 1;
                } while (uVar22 < *(uint *)(pCVar25 + 0x28));
              }
              uVar16 = *(uint *)(*(long *)(param_2 + 0x40) + (long)puVar5 * 4);
              uVar22 = (ulong)uVar16;
              uVar18 = *(uint *)(*(long *)(param_2 + 0x40) + (ulong)(uVar18 + 1) * 4);
              if (uVar16 < uVar18) {
                do {
                  uVar42 = *(undefined8 *)(*(long *)(param_2 + 0x38) + uVar22 * 8);
                  CRecordVector<unsigned_long_long>::ReserveOnePosition
                            ((CRecordVector<unsigned_long_long> *)&local_570);
                  uVar30 = uStack_568 & 0xffffffff;
                  uStack_568 = CONCAT44(uStack_568._4_4_,(int)uStack_568 + 1);
                  *(undefined8 *)(local_570 + uVar30 * 8) = uVar42;
                  uVar22 = uVar22 + 1;
                } while (uVar18 != uVar22);
              }
              goto LAB_1000a57c4;
            }
          }
        }
        else {
          uVar16 = (**(code **)(*local_390 + 0x20))(local_390,2,puVar5,3);
          if (uVar16 == 0) {
            if (uVar17 != 0) {
              uVar31 = 0;
              uVar19 = *(uint *)(*(long *)(param_2 + 0x198) + (long)puVar5 * 4);
              do {
                if (*(char *)(*(long *)(param_2 + 0x88) + (ulong)uVar19 * 0x10 + 0xc) == '\x01') {
                  uVar16 = (**(code **)(*local_390 + 0x20))(local_390,1,(ulong)uVar19,3);
                  if (uVar16 != 0) goto LAB_1000a63f0;
                  uVar31 = uVar31 + 1;
                }
                uVar19 = uVar19 + 1;
              } while (uVar31 < uVar17);
            }
            goto LAB_1000a51d8;
          }
        }
LAB_1000a63f0:
        local_77c = uVar16;
LAB_1000a63f4:
        CEncoder::~CEncoder((CEncoder *)&local_700);
        CCompressionMethodMode::~CCompressionMethodMode((CCompressionMethodMode *)&local_5f8);
        uVar22 = (ulong)local_77c;
        goto LAB_1000a650c;
      }
      local_750 = (void *)0x0;
      uStack_748 = 0;
      if ((local_390 == (long *)0x0) ||
         (uVar16 = (**(code **)(*local_390 + 0x20))(local_390,2,puVar5,4), uVar16 == 0)) {
        if (uVar17 == 0) {
          uVar43 = 0;
        }
        else {
          uVar16 = 0;
          uVar43 = 0;
          uVar31 = *(uint *)(*(long *)(param_2 + 0x198) + (long)puVar5 * 4);
          do {
            plVar37 = (long *)(*(long *)(param_2 + 0x88) + (ulong)uVar31 * 0x10);
            if (*(char *)((long)plVar37 + 0xc) == '\x01') {
              uVar16 = uVar16 + 1;
              uVar19 = *(uint *)((long)local_3a8 + (ulong)uVar31 * 4);
              if ((int)uVar19 < 0) goto LAB_1000a53f4;
              bVar48 = *(byte *)(*(long *)(*(long *)param_3 + (ulong)uVar19 * 8) + 0x3c) ^ 1;
            }
            else {
LAB_1000a53f4:
              bVar48 = 0;
            }
            CRecordVector<unsigned_char>::ReserveOnePosition
                      ((CRecordVector<unsigned_char> *)&local_750);
            uVar22 = uStack_748 & 0xffffffff;
            uStack_748 = CONCAT44(uStack_748._4_4_,(int)uStack_748 + 1);
            *(byte *)((long)local_750 + uVar22) = bVar48 & 1;
            if ((bVar48 & 1) != 0) {
              uVar43 = *plVar37 + uVar43;
            }
            uVar31 = uVar31 + 1;
          } while (uVar16 < uVar17);
        }
        uVar22 = local_558;
        uVar30 = local_558 & 0xffffffff;
        local_718 = (long *)0x0;
        pIVar26 = operator_new(0x40);
        *(undefined ***)pIVar26 = &PTR_QueryInterface_100177620;
        *(undefined ***)(pIVar26 + 8) = &PTR_QueryInterface_100177658;
        *(undefined8 *)(pIVar26 + 0x18) = 0;
        *(undefined4 *)(pIVar26 + 0x10) = 1;
        if (param_6[0x2b] == (CUpdateOptions)0x1) {
          this_02 = (CRepackStreamBase *)0x0;
          if (local_1c8 != 0) {
            this_02 = (CRepackStreamBase *)(local_1c8 + 8);
          }
          local_5b0 = (long *)0x0;
          CStreamBinder::CreateStreams2
                    ((CStreamBinder *)local_190,(CMyComPtr *)&local_718,(CMyComPtr *)&local_5b0);
          uVar16 = CStreamBinder::Create_ReInit((CStreamBinder *)local_190);
          lVar34 = local_1c8;
          plVar37 = local_5b0;
          if (uVar16 == 0) {
            if (local_5b0 != (long *)0x0) {
              (**(code **)(*local_5b0 + 8))(local_5b0);
            }
            plVar27 = *(long **)(lVar34 + 0x48);
            if (plVar27 != (long *)0x0) {
              (**(code **)(*plVar27 + 0x10))();
            }
            *(long **)(lVar34 + 0x48) = plVar37;
            if (param_1 != (IInStream *)0x0) {
              (**(code **)(*(long *)param_1 + 8))(param_1);
            }
            if (local_1d0 != (IInStream *)0x0) {
              (**(code **)(*(long *)local_1d0 + 0x10))();
            }
            local_1b8 = *(undefined8 *)(param_2 + 0x178);
            local_1d0 = param_1;
            local_1b0 = param_2;
            local_1a8 = uVar18;
            if (local_5b0 != (long *)0x0) {
              (**(code **)(*local_5b0 + 0x10))();
            }
            plVar27 = (long *)0x0;
            goto LAB_1000a56a0;
          }
          if (local_5b0 != (long *)0x0) {
            (**(code **)(*local_5b0 + 0x10))();
          }
LAB_1000a572c:
          bVar14 = false;
          local_77c = uVar16;
LAB_1000a573c:
          (**(code **)(*(long *)pIVar26 + 0x10))(pIVar26);
        }
        else {
          plVar27 = operator_new(0x60);
          plVar27[6] = 0;
          plVar27[7] = 0;
          *(undefined4 *)(plVar27 + 8) = 0;
          *plVar27 = (long)&PTR_QueryInterface_100177758;
          plVar27[10] = 0;
          *(undefined4 *)(plVar27 + 0xb) = 0;
          pvVar28 = operator_new__(0x10000);
          plVar27[9] = (long)pvVar28;
          *(undefined4 *)(plVar27 + 0xb) = 0;
          *(undefined4 *)(plVar27 + 8) = 1;
          local_702 = 0;
          local_718 = plVar27;
          ::UString::UString((UString *)&local_5b0);
          local_760[0] = (long *)0x0;
          local_703 = (ICryptoGetTextPassword)0x0;
          in_stack_fffffffffffff800 = in_stack_fffffffffffff800 & 0xffffff00;
          uVar18 = CDecoder::Decode(aIStack_268,(ulonglong)param_1,*(CFolders **)(param_2 + 0x178),
                                    (uint)param_2,puVar5,(ISequentialOutStream *)0x0,
                                    (ICompressProgressInfo *)0x0,(ISequentialInStream **)0x0,
                                    (bool *)local_760,&local_703,pbVar24,
                                    (bool *)((long)&local_702 + 1),(UString *)&local_702,
                                    SUB81(&local_5b0,0),in_stack_fffffffffffff800,0);
          plVar37 = local_760[0];
          bVar14 = uVar18 == 0;
          if (bVar14) {
            if (local_760[0] != (long *)0x0) {
              (**(code **)(*local_760[0] + 8))(local_760[0]);
              if ((long *)plVar27[10] != (long *)0x0) {
                (**(code **)(*(long *)plVar27[10] + 0x10))();
              }
              plVar27[10] = (long)plVar37;
              uVar18 = local_77c;
              goto LAB_1000a55d4;
            }
            bVar14 = false;
            local_77c = 0x80004005;
          }
          else {
LAB_1000a55d4:
            local_77c = uVar18;
            if (local_760[0] != (long *)0x0) {
              (**(code **)(*local_760[0] + 0x10))();
            }
          }
          if (local_5b0 != (long *)0x0) {
            operator_delete__(local_5b0);
          }
          if (!bVar14) {
            bVar14 = false;
            goto LAB_1000a573c;
          }
          this_02 = (CRepackStreamBase *)(plVar27 + 1);
LAB_1000a56a0:
          plVar37 = local_390;
          *(CDbEx **)(this_02 + 0x20) = param_2;
          if (local_390 != (long *)0x0) {
            (**(code **)(*local_390 + 8))(local_390);
          }
          if (*(long **)(this_02 + 0x28) != (long *)0x0) {
            (**(code **)(**(long **)(this_02 + 0x28) + 0x10))();
          }
          plVar11 = local_398;
          *(long **)(this_02 + 0x28) = plVar37;
          if (local_398 != (long *)0x0) {
            (**(code **)(*local_398 + 8))(local_398);
          }
          if (*(long **)(this_02 + 0x30) != (long *)0x0) {
            (**(code **)(**(long **)(this_02 + 0x30) + 0x10))();
          }
          *(long **)(this_02 + 0x30) = plVar11;
          uVar51 = *(undefined4 *)(*(long *)(param_2 + 0x198) + (long)puVar5 * 4);
          *(void ***)(this_02 + 0x10) = &local_750;
          *(undefined4 *)(this_02 + 0x18) = uVar51;
          *(undefined4 *)(this_02 + 0x1c) = 0;
          this_02[1] = (CRepackStreamBase)0x0;
          uVar16 = CRepackStreamBase::ProcessEmptyFiles(this_02);
          plVar37 = local_718;
          if (uVar16 != 0) goto LAB_1000a572c;
          *(CDbEx **)(pIVar26 + 0x38) = param_2;
          *(undefined4 *)(pIVar26 + 0x30) = uVar51;
          *(undefined8 *)(pIVar26 + 0x20) = 0;
          *(void ***)(pIVar26 + 0x28) = &local_750;
          if (local_718 != (long *)0x0) {
            (**(code **)(*local_718 + 8))(local_718);
          }
          if (*(long **)(pIVar26 + 0x18) != (long *)0x0) {
            (**(code **)(**(long **)(pIVar26 + 0x18) + 0x10))();
          }
          *(long **)(pIVar26 + 0x18) = plVar37;
          if (param_6[0x2b] == (CUpdateOptions)0x1) {
            uVar18 = CVirtThread::Start((CVirtThread *)&local_388);
            uVar16 = uVar18;
            if (0 < (int)uVar18) {
              uVar16 = uVar18 & 0xffff | 0x88000000;
            }
            if (uVar18 != 0) goto LAB_1000a572c;
          }
          pCVar25 = (CFolder *)
                    CObjectVector<NArchive::N7z::CFolder>::AddNew
                              ((CObjectVector<NArchive::N7z::CFolder> *)&local_530);
          uVar18 = CEncoder::Encode1((CEncoder *)&local_700,pIVar26,&local_3d0,uVar43,pCVar25,
                                     local_3e0,(CRecordVector *)&local_560,
                                     (ICompressProgressInfo *)local_3d8);
          if (uVar18 == 0x20000002) {
LAB_1000a59c0:
            bVar14 = false;
            local_77c = 0x80004005;
            goto LAB_1000a573c;
          }
          local_7e8 = *(ulonglong *)(pIVar26 + 0x20);
          if (uVar18 == 0) {
            CEncoder::Encode_Post((CEncoder *)&local_700,local_7e8,(CRecordVector *)&local_570);
          }
          if (param_6[0x2b] == (CUpdateOptions)0x1) {
            (**(code **)(*(long *)pIVar26 + 0x10))(pIVar26);
            if (local_718 != (long *)0x0) {
              (**(code **)(*local_718 + 0x10))();
              local_718 = (long *)0x0;
            }
            uVar19 = _Event_Wait(auStack_300);
            uVar31 = local_1d4;
            uVar16 = uVar19;
            if (0 < (int)uVar19) {
              uVar16 = uVar19 & 0xffff | 0x88000000;
            }
            if (uVar19 == 0) {
              if ((local_1d4 == 1) || ((local_1d8 & 1) != 0)) {
                if (local_398 == (long *)0x0) {
LAB_1000a5b08:
                  if (uVar31 == 0) goto LAB_1000a5aa4;
                  goto LAB_1000a5b38;
                }
                uVar51 = 6;
                if (local_1d4 != 0) {
                  uVar51 = 2;
                }
                uVar16 = (**(code **)(*local_398 + 0x18))
                                   (local_398,1,
                                    *(undefined4 *)(*(long *)(param_2 + 0x198) + (long)puVar5 * 4),
                                    uVar51);
                if (uVar16 == 0) goto LAB_1000a5b08;
                local_77c = uVar16;
              }
              else {
LAB_1000a5aa4:
                if (uVar31 == 0 && uVar18 == 0) {
                  if (uVar31 != 0) {
                    local_77c = uVar31;
                  }
                  if (local_80 == uVar43) {
                    pIVar26 = (ISequentialInStream *)0x0;
                    goto LAB_1000a5b64;
                  }
LAB_1000a5b38:
                  local_77c = 0x80004005;
                }
                else {
                  if (uVar31 == 0) {
                    pIVar26 = (ISequentialInStream *)0x0;
                    goto LAB_1000a5b58;
                  }
                  local_77c = uVar31;
                }
              }
              bVar14 = false;
            }
            else {
              bVar14 = false;
              local_77c = uVar16;
            }
          }
          else {
            uVar16 = *(uint *)(plVar27 + 0xb);
            if (uVar16 != 0) {
              if (uVar16 != 1) {
                bVar14 = false;
                local_77c = uVar16;
                goto LAB_1000a573c;
              }
              if ((local_398 != (long *)0x0) &&
                 (uVar16 = (**(code **)(*local_398 + 0x18))(local_398,2,puVar5,2), uVar16 != 0))
              goto LAB_1000a572c;
              goto LAB_1000a59c0;
            }
LAB_1000a5b58:
            if (uVar18 == 0) {
LAB_1000a5b64:
              if (*(int *)(this_02 + 0x1c) == *(int *)(*(long *)(this_02 + 0x10) + 8)) {
                bVar14 = local_7e8 == uVar43;
                uVar18 = local_77c;
                if (!bVar14) {
                  uVar18 = 0x80004005;
                }
              }
              else {
                bVar14 = false;
                uVar18 = 0x80004005;
              }
            }
            else {
              bVar14 = false;
            }
            local_77c = uVar18;
            if (pIVar26 != (ISequentialInStream *)0x0) goto LAB_1000a573c;
          }
        }
        if (local_718 != (long *)0x0) {
          (**(code **)(*local_718 + 0x10))();
        }
        bVar41 = false;
        if (bVar14) {
          if ((uint)uVar22 < (uint)local_558) {
            lVar34 = *(long *)(local_3d8 + 0x30);
            lVar35 = (local_558 & 0xffffffff) - uVar30;
            plVar37 = (long *)(local_560 + uVar30 * 8);
            do {
              lVar34 = *plVar37 + lVar34;
              *(long *)(local_3d8 + 0x30) = lVar34;
              lVar35 = lVar35 + -1;
              plVar37 = plVar37 + 1;
            } while (lVar35 != 0);
          }
          *(ulonglong *)(local_3d8 + 0x28) = *(long *)(local_3d8 + 0x28) + local_7e8;
          bVar41 = true;
        }
      }
      else {
        bVar41 = false;
        local_77c = uVar16;
      }
      if (local_750 != (void *)0x0) {
        operator_delete__(local_750);
      }
      if (!bVar41) goto LAB_1000a63f4;
LAB_1000a57c4:
      uVar18 = puVar32[1];
      CRecordVector<int>::ReserveOnePosition((CRecordVector<int> *)&local_580);
      uVar22 = local_578 & 0xffffffff;
      local_578 = CONCAT44(local_578._4_4_,(uint)local_578 + 1);
      *(uint *)(local_580 + uVar22 * 4) = uVar18;
      if (uVar17 != 0) {
        uVar18 = 0;
        uVar16 = *(uint *)(*(long *)(param_2 + 0x198) + (long)puVar5 * 4);
        do {
          if (*(char *)(*(long *)(param_2 + 0x88) + (ulong)uVar16 * 0x10 + 0xc) == '\x01') {
            uVar18 = uVar18 + 1;
            uVar31 = *(uint *)((long)local_3a8 + (ulong)uVar16 * 4);
            if ((-1 < (int)uVar31) &&
               (lVar34 = *(long *)(*(long *)param_3 + (ulong)uVar31 * 8),
               (*(byte *)(lVar34 + 0x3c) & 1) == 0)) {
              ::UString::UString((UString *)&local_5b0);
              GetFile((CDatabase *)param_2,uVar16,(CFileItem *)&local_718,(CFileItem2 *)&local_750);
              if (*(char *)(lVar34 + 0x3d) == '\x01') {
                local_730 = *(uint *)(lVar34 + 0x38);
                local_728 = *(undefined1 *)(lVar34 + 0x40);
                local_72c = *(undefined1 *)(lVar34 + 0x41);
                uStack_748 = *(ulong *)(lVar34 + 0x10);
                local_750 = *(void **)(lVar34 + 8);
                local_72b = *(undefined2 *)(lVar34 + 0x42);
                local_740 = *(undefined8 *)(lVar34 + 0x18);
                local_727 = *(byte *)(lVar34 + 0x3e);
                local_729 = 0;
                local_70b = *(byte *)(lVar34 + 0x3f);
                ::UString::operator=((UString *)&local_5b0,(UString *)(lVar34 + 0x28));
              }
              else {
                CDatabase::GetPath((CDatabase *)param_2,uVar16,(UString *)&local_5b0);
              }
              CArchiveDatabaseOut::AddFile
                        ((CArchiveDatabaseOut *)&local_5a0,(CFileItem *)&local_718,
                         (CFileItem2 *)&local_750,(UString *)&local_5b0);
              if (local_5b0 != (long *)0x0) {
                operator_delete__(local_5b0);
              }
            }
          }
          uVar16 = uVar16 + 1;
        } while (uVar18 < uVar17);
      }
      uVar44 = uVar44 + 1;
    } while (uVar44 < *(uint *)(plVar45 + 3));
  }
  uVar18 = *(uint *)(plVar45 + 1);
  if (uVar18 == 0) {
    CEncoder::~CEncoder((CEncoder *)&local_700);
    CCompressionMethodMode::~CCompressionMethodMode((CCompressionMethodMode *)&local_5f8);
    uVar22 = (ulong)local_77c;
  }
  else {
    local_5a8 = 0;
    local_5b0 = (long *)0x0;
    CRecordVector<NArchive::N7z::CRefItem>::ClearAndReserve
              ((CRecordVector<NArchive::N7z::CRefItem> *)&local_5b0,uVar18);
    uVar44 = 0;
    local_5a8 = CONCAT44(local_5a8._4_4_,uVar18);
    CVar6 = param_6[0x29];
    do {
      uVar17 = *(uint *)(*plVar45 + uVar44 * 4);
      CRefItem::Construct((CRefItem *)(local_5b0 + uVar44 * 3),uVar17,
                          *(CUpdateItem **)(*(long *)param_3 + (ulong)uVar17 * 8),(bool)CVar6);
      uVar44 = uVar44 + 1;
    } while (uVar44 != uVar18);
    local_702 = CONCAT11(CVar6,local_702._0_1_);
    CRecordVector<NArchive::N7z::CRefItem>::Sort
              ((CRecordVector<NArchive::N7z::CRefItem> *)&local_5b0,CompareUpdateItems,
               (void *)((long)&local_702 + 1));
    uVar22 = (ulong)uVar18 * 4;
    pvVar28 = operator_new__(uVar22);
    uVar44 = 0;
    plVar45 = local_5b0 + 1;
    do {
      *(int *)((long)pvVar28 + uVar44) = (int)*plVar45;
      uVar44 = uVar44 + 4;
      plVar45 = plVar45 + 3;
    } while (uVar22 != uVar44);
    uVar17 = 0;
    do {
      if (uVar18 <= uVar17) {
        cVar15 = '\0';
        uVar22 = (ulong)local_77c;
        break;
      }
      uVar44 = 0;
      pwVar46 = (wchar_t *)0x0;
      uVar43 = 0;
      while( true ) {
        iVar40 = (int)uVar44;
        lVar34 = *(long *)(*(long *)param_3 +
                          (ulong)*(uint *)((long)pvVar28 + (ulong)(uVar17 + iVar40) * 4) * 8);
        uVar43 = *(long *)(lVar34 + 0x20) + uVar43;
        if (*(ulong *)(param_6 + 0x20) < uVar43) break;
        if (param_6[0x28] == (CUpdateOptions)0x1) {
          iVar20 = ::UString::ReverseFind_PathSepar((UString *)(lVar34 + 0x28));
          iVar21 = ::UString::ReverseFind((UString *)(lVar34 + 0x28),L'.');
          if (iVar20 < iVar21) {
            uVar16 = iVar21 + 1;
          }
          else {
            uVar16 = *(uint *)(lVar34 + 0x30);
          }
          pwVar1 = (wchar_t *)(*(long *)(lVar34 + 0x28) + (ulong)uVar16 * 4);
          if (uVar44 == 0) {
            pwVar46 = pwVar1;
          }
          else {
            iVar20 = StringsAreEqualNoCase(pwVar1,pwVar46);
            if (iVar20 == 0) break;
          }
        }
        uVar44 = uVar44 + 1;
        if ((uVar18 <= uVar17 + iVar40 + 1) || (uVar4 <= (uVar44 & 0xffffffff))) break;
      }
      uVar16 = (uint)uVar44;
      if (uVar16 < 2) {
        uVar16 = 1;
      }
      uVar22 = CLocalProgress::SetCur(local_3d8);
      if ((int)uVar22 != 0) {
        cVar15 = '\x01';
        break;
      }
      this_00 = operator_new(0xf8);
      *(undefined4 *)(this_00 + 0x10) = 0;
      *(undefined ***)this_00 = &PTR_QueryInterface_100177280;
      *(undefined ***)(this_00 + 8) = &PTR_QueryInterface_1001772b8;
      *(undefined8 *)(this_00 + 0x18) = 0;
      *(undefined8 *)(this_00 + 0x80) = 0;
      *(undefined8 *)(this_00 + 0x78) = 0;
      *(undefined8 *)(this_00 + 0x68) = 0;
      *(undefined4 *)(this_00 + 0x70) = 0;
      *(undefined8 *)(this_00 + 0x90) = 0;
      *(undefined8 *)(this_00 + 0x88) = 0;
      *(undefined8 *)(this_00 + 0xa0) = 0;
      *(undefined8 *)(this_00 + 0x98) = 0;
      *(undefined8 *)(this_00 + 0xb0) = 0;
      *(undefined8 *)(this_00 + 0xa8) = 0;
      *(undefined8 *)(this_00 + 0xc0) = 0;
      *(undefined8 *)(this_00 + 0xb8) = 0;
      *(undefined8 *)(this_00 + 0xd0) = 0;
      *(undefined8 *)(this_00 + 200) = 0;
      *(undefined8 *)(this_00 + 0xe0) = 0;
      *(undefined8 *)(this_00 + 0xd8) = 0;
      *(undefined8 *)(this_00 + 0xf0) = 0;
      *(undefined8 *)(this_00 + 0xe8) = 0;
      (*(code *)puVar8)();
      uVar51 = *(undefined4 *)(param_6 + 0x2c);
      bVar48 = (byte)((uint)uVar51 >> 8);
      uVar49 = (undefined1)((uint)uVar51 >> 0x10);
      uVar50 = (undefined1)((uint)uVar51 >> 0x18);
      uVar52 = CONCAT16(uVar50,(uint6)CONCAT14(uVar49,(uint)bVar48 << 0x10));
      uVar42 = CONCAT17(uVar50,CONCAT16(uVar50,CONCAT15(uVar49,(int5)CONCAT34((int3)((uint7)uVar52
                                                                                    >> 0x20),
                                                                              CONCAT13(bVar48,(int3)
                                                  CONCAT52((int5)((uint7)uVar52 >> 0x10),
                                                           CONCAT11((char)uVar51,(char)uVar51)))))))
      ;
      uVar42 = NEON_ext(uVar42,uVar42,2,1);
      *(uint *)(this_00 + 0x70) =
           CONCAT13(uVar50,CONCAT12(bVar48,CONCAT11((char)((ulong)uVar42 >> 0x30),
                                                    (char)((ulong)uVar42 >> 0x10))));
      CFolderInStream::Init(this_00,param_5,(uint *)((long)pvVar28 + (ulong)uVar17 * 4),uVar16);
      uVar31 = (uint)local_558;
      uVar44 = local_558 & 0xffffffff;
      pCVar25 = (CFolder *)
                CObjectVector<NArchive::N7z::CFolder>::AddNew
                          ((CObjectVector<NArchive::N7z::CFolder> *)&local_530);
      uVar22 = CEncoder::Encode1((CEncoder *)&local_700,(ISequentialInStream *)this_00,&local_3d0,
                                 uVar43,pCVar25,local_3e0,(CRecordVector *)&local_560,
                                 (ICompressProgressInfo *)local_3d8);
      if ((int)uVar22 == 0) {
        if (*(int *)(this_00 + 0x80) == *(int *)(this_00 + 0x5c)) {
          uVar43 = *(ulonglong *)(this_00 + 0x20);
          CEncoder::Encode_Post((CEncoder *)&local_700,uVar43,(CRecordVector *)&local_570);
          lVar34 = 0;
          if (uVar31 < (uint)local_558) {
            lVar35 = (local_558 & 0xffffffff) - uVar44;
            plVar45 = (long *)(local_560 + uVar44 * 8);
            do {
              lVar34 = *plVar45 + lVar34;
              lVar35 = lVar35 + -1;
              plVar45 = plVar45 + 1;
            } while (lVar35 != 0);
          }
          uVar44 = 0;
          local_7b0 = 0;
          local_7c0 = 0;
          local_7c4 = 0;
          *(long *)(local_3d8 + 0x30) = *(long *)(local_3d8 + 0x30) + lVar34;
          uVar31 = uVar17;
          do {
            puVar32 = *(uint **)(*(long *)param_3 +
                                (ulong)*(uint *)((long)pvVar28 + (ulong)uVar31 * 4) * 8);
            ::UString::UString((UString *)local_760);
            if (*(char *)((long)puVar32 + 0x3d) == '\x01') {
              local_730 = puVar32[0xe];
              local_728 = (undefined1)puVar32[0x10];
              local_72c = *(undefined1 *)((long)puVar32 + 0x41);
              uStack_748 = *(ulong *)(puVar32 + 4);
              local_750 = *(void **)(puVar32 + 2);
              local_72b = *(undefined2 *)((long)puVar32 + 0x42);
              local_740 = *(undefined8 *)(puVar32 + 6);
              local_727 = *(byte *)((long)puVar32 + 0x3e);
              local_729 = 0;
              local_718 = *(long **)(puVar32 + 8);
              local_70b = *(byte *)((long)puVar32 + 0x3f);
              local_70c = ((local_70b | local_727) & 1) == 0 && local_718 != (long *)0x0;
              ::UString::operator=((UString *)local_760,(UString *)(puVar32 + 10));
            }
            else {
              GetFile((CDatabase *)param_2,*puVar32,(CFileItem *)&local_718,(CFileItem2 *)&local_750
                     );
              CDatabase::GetPath((CDatabase *)param_2,*puVar32,(UString *)local_760);
            }
            cVar15 = '\x01';
            if (((local_727 & 1) == 0) && ((local_70b & 1) == 0)) {
              if ((*(byte *)(*(long *)(this_00 + 0x78) + uVar44) & 1) == 0) {
                local_7c0 = *(long *)(puVar32 + 8) + local_7c0;
                cVar15 = 'L';
              }
              else {
                local_710 = *(undefined4 *)(*(long *)(this_00 + 0x98) + uVar44 * 4);
                plVar45 = *(long **)(*(long *)(this_00 + 0x88) + uVar44 * 8);
                local_70c = plVar45 != (long *)0x0;
                if ((bool)local_70c) {
                  local_7c4 = local_7c4 + 1;
                }
                if (*(char *)(*(long *)(this_00 + 0xb8) + uVar44) == '\x01') {
                  if (this_00[0x71] == (CFolderInStream)0x1) {
                    local_72c = 1;
                    local_750 = *(void **)(*(long *)(this_00 + 0xd8) + uVar44 * 8);
                  }
                  if (this_00[0x72] == (CFolderInStream)0x1) {
                    local_72b = CONCAT11(local_72b._1_1_,1);
                    uStack_748 = *(ulong *)(*(long *)(this_00 + 0xe8) + uVar44 * 8);
                  }
                  if (this_00[0x70] == (CFolderInStream)0x1) {
                    local_72b = CONCAT11(1,(undefined1)local_72b);
                    local_740 = *(undefined8 *)(*(long *)(this_00 + 200) + uVar44 * 8);
                  }
                  if (this_00[0x73] == (CFolderInStream)0x1) {
                    local_728 = 1;
                    local_730 = *(uint *)(*(long *)(this_00 + 0xa8) + uVar44 * 4);
                  }
                }
                local_718 = plVar45;
                local_70a = local_70c;
                CArchiveDatabaseOut::AddFile
                          ((CArchiveDatabaseOut *)&local_5a0,(CFileItem *)&local_718,
                           (CFileItem2 *)&local_750,(UString *)local_760);
                cVar15 = '\0';
                local_7b0 = (long)plVar45 + local_7b0;
              }
            }
            else {
              local_77c = 0x80004005;
            }
            if (local_760[0] != (long *)0x0) {
              operator_delete__(local_760[0]);
            }
            if ((cVar15 != 'L') && (cVar15 != '\0')) goto LAB_1000a6160;
            uVar44 = uVar44 + 1;
            uVar31 = uVar31 + 1;
          } while (uVar16 != uVar44);
          if (local_7b0 == uVar43) {
            *(ulonglong *)(local_3d8 + 0x28) = *(long *)(local_3d8 + 0x28) + uVar43;
            CRecordVector<int>::ReserveOnePosition((CRecordVector<int> *)&local_580);
            uVar44 = local_578 & 0xffffffff;
            local_578 = CONCAT44(local_578._4_4_,(uint)local_578 + 1);
            *(int *)(local_580 + uVar44 * 4) = local_7c4;
            uVar17 = uVar16 + uVar17;
            if (local_7c0 - 1U < local_7a0) {
              local_7a0 = local_7a0 - local_7c0;
              uVar16 = (**(code **)(*(long *)param_5 + 0x18))();
              cVar15 = uVar16 != 0;
              if (!(bool)cVar15) {
                uVar16 = local_77c;
              }
              uVar22 = (ulong)uVar16;
            }
            else {
              cVar15 = '\0';
LAB_1000a6160:
              uVar22 = (ulong)local_77c;
            }
            goto LAB_1000a6164;
          }
        }
        cVar15 = '\x01';
        uVar22 = 0x80004005;
      }
      else {
        cVar15 = '\x01';
      }
LAB_1000a6164:
      (**(code **)(*(long *)this_00 + 0x10))(this_00);
      local_77c = (uint)uVar22;
    } while (cVar15 == '\0');
    operator_delete__(pvVar28);
    if (local_5b0 != (long *)0x0) {
      operator_delete__(local_5b0);
    }
    CEncoder::~CEncoder((CEncoder *)&local_700);
    CCompressionMethodMode::~CCompressionMethodMode((CCompressionMethodMode *)&local_5f8);
    if ((cVar15 != '&') && (cVar15 != '\0')) goto LAB_1000a650c;
  }
  local_7d8 = local_7d8 + 1;
  uVar44 = uVar22;
  if ((local_3b0 & 0xffffffff) <= local_7d8) goto LAB_1000a640c;
  goto LAB_1000a4f1c;
}

