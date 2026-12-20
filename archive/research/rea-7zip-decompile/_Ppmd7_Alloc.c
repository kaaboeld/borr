function _Ppmd7_Alloc @ 100014a94


undefined8 _Ppmd7_Alloc(long param_1,int param_2,undefined8 *param_3)

{
  long lVar1;
  
  if ((*(long *)(param_1 + 0x40) == 0) || (*(int *)(param_1 + 0x34) != param_2)) {
    (*(code *)param_3[1])(param_3);
    *(undefined4 *)(param_1 + 0x34) = 0;
    *(undefined8 *)(param_1 + 0x40) = 0;
    *(uint *)(param_1 + 0x3c) = -param_2 & 3U;
    lVar1 = (*(code *)*param_3)(param_3,(-param_2 & 3U) + param_2);
    *(long *)(param_1 + 0x40) = lVar1;
    if (lVar1 == 0) {
      return 0;
    }
    *(int *)(param_1 + 0x34) = param_2;
  }
  return 1;
}

