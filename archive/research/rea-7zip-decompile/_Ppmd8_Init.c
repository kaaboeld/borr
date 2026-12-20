function _Ppmd8_Init @ 100017104


void _Ppmd8_Init(long param_1,undefined4 param_2,undefined4 param_3)

{
  *(undefined4 *)(param_1 + 0x24) = param_2;
  *(undefined4 *)(param_1 + 0x28) = param_3;
  _Ppmd8_RestartModel();
  return;
}

