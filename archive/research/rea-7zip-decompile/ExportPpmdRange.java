// Export decompiled pseudocode of PPMd, range encoder, and 7z filter-choice functions.
// Usage as analyzeHeadless postScript:
//   ExportPpmdRange.java <outdir>
import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.ArrayList;
import java.util.List;

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;

public class ExportPpmdRange extends GhidraScript {
	private static final String[] WANTED = {
		"_Ppmd7_Construct",
		"_Ppmd7_Alloc",
		"_Ppmd7_Init",
		"_Ppmd7_MakeEscFreq",
		"_Ppmd7_Update1",
		"_Ppmd7_Update1_0",
		"_Ppmd7_Update2",
		"_Ppmd7_UpdateModel",
		"_Ppmd7_RestartModel",
		"_Ppmd7_Rescale",
		"_Ppmd7_CreateSuccessors",
		"_Ppmd7_NextContext",
		"_Ppmd7z_EncodeSymbols",
		"_Ppmd7z_DecodeSymbol",
		"_Ppmd7z_Init_RangeEnc",
		"_Ppmd7z_RangeEnc_ShiftLow",
		"_Ppmd7z_Flush_RangeEnc",
		"_Ppmd7z_RangeDec_Init",
		"_Ppmd8_Init",
		"_Ppmd8_MakeEscFreq",
		"_Ppmd8_Update1",
		"_Ppmd8_Update1_0",
		"_Ppmd8_Update2",
		"_Ppmd8_UpdateModel",
		"_Ppmd8_EncodeSymbol",
		"_RangeEnc_ShiftLow",
		"_RangeEnc_FlushStream",
		"_LitEnc_Encode",
		"_LenEnc_Encode",
		"_LzmaEnc_Init",
		"_LzmaEnc_InitPrices",
		"_LzmaEnc_SetProps",
		"_LzmaEncProps_Init",
		"_LzmaEncProps_Normalize",
		"_LzmaEnc_CodeOneBlock",
		"_Delta_Encode",
		"_Bcj2Enc_Encode",
		"__ZN8NArchive3N7z9CAnalysis14GetFilterGroupEjRKNS0_11CUpdateItemERNS0_11CFilterModeE",
		"__ZN8NArchive3N7z11CFilterMode8SetDeltaEv",
		"__ZN8NArchive3N7z8CHandler13SetPropertiesEPKPKwPK14tagPROPVARIANTj",
		"__ZN8NArchive3N7zL14AddBcj2MethodsERNS0_22CCompressionMethodModeE",
		"__ZN8NArchive3N7zL16AddBondForFilterERNS0_22CCompressionMethodModeE",
		"__ZN8NArchive3N7zL8GetGroupER13CRecordVectorINS0_12CFilterMode2EERKS2_",
		"__ZN8NArchive3N7z8CHandler13SetMainMethodERNS0_22CCompressionMethodModeE",
		"__ZN8NArchive3N7z11COutHandler11SetPropertyEPKwRK14tagPROPVARIANT",
		"__ZNK12CMethodProps8GetLevelEv"
	};

	@Override
	public void run() throws Exception {
		String[] args = getScriptArgs();
		String outDir = args.length > 0 ? args[0]
			: "/Users/kaaboeld/Work/gamedev/tamatama/rea-7zip-decompile";
		File dir = new File(outDir);
		if (!dir.isDirectory() && !dir.mkdirs()) {
			throw new Exception("cannot create " + outDir);
		}

		List<Function> all = new ArrayList<Function>();
		FunctionIterator it = currentProgram.getFunctionManager().getFunctions(true);
		while (it.hasNext()) {
			all.add(it.next());
		}

		DecompInterface decomp = new DecompInterface();
		decomp.openProgram(currentProgram);

		PrintWriter index = new PrintWriter(new FileWriter(new File(dir, "ppmd_range_index.txt")));
		index.println("program " + currentProgram.getName());
		index.println("functions " + all.size());
		index.println();

		int ok = 0;
		int missing = 0;
		for (String want : WANTED) {
			Function found = findFunction(all, want);
			if (found == null) {
				index.println("MISSING " + want);
				missing++;
				continue;
			}
			String safe = found.getName().replaceAll("[^A-Za-z0-9_]+", "_");
			File out = new File(dir, safe + ".c");
			DecompileResults res = decomp.decompileFunction(found, 180, monitor);
			if (res == null || !res.decompileCompleted() || res.getDecompiledFunction() == null) {
				String err = res == null ? "null result" : res.getErrorMessage();
				index.println("FAIL " + found.getName() + " @ " + found.getEntryPoint() + " " + err);
				try (PrintWriter w = new PrintWriter(new FileWriter(out))) {
					w.println("function " + found.getName() + " @ " + found.getEntryPoint());
					w.println("decompile failed: " + err);
				}
				continue;
			}
			try (PrintWriter w = new PrintWriter(new FileWriter(out))) {
				w.println("function " + found.getName() + " @ " + found.getEntryPoint());
				w.println();
				w.print(res.getDecompiledFunction().getC());
			}
			index.println("OK " + found.getName() + " @ " + found.getEntryPoint() + " -> " + out.getName());
			ok++;
			println("wrote " + out.getAbsolutePath());
		}

		index.println();
		index.println("exported " + ok + " missing " + missing);
		index.close();
		decomp.dispose();
		println("index written, exported " + ok);
	}

	private Function findFunction(List<Function> all, String want) {
		String alt = want.startsWith("_") ? want.substring(1) : "_" + want;
		for (Function f : all) {
			String name = f.getName();
			if (name.equals(want) || name.equals(alt)) {
				return f;
			}
		}
		for (Function f : all) {
			String name = f.getName();
			if (name.contains(want) || want.contains(name)) {
				return f;
			}
		}
		return null;
	}
}
