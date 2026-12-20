// Export decompiled pseudocode of one function.
// Usage as analyzeHeadless postScript: ExportDeltaEncode.java <function> <outfile>
import java.io.FileWriter;
import java.io.PrintWriter;

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;

public class ExportDeltaEncode extends GhidraScript {
	@Override
	public void run() throws Exception {
		String[] args = getScriptArgs();
		String want = args.length > 0 ? args[0] : "_Delta_Encode";
		String outPath = args.length > 1 ? args[1]
			: "/Users/kaaboeld/Work/gamedev/tamatama/rea-7zip-decompile/delta_headless.txt";

		Function found = null;
		FunctionIterator it = currentProgram.getFunctionManager().getFunctions(true);
		while (it.hasNext()) {
			Function f = it.next();
			String name = f.getName();
			if (name.equals(want) || name.equals(want.startsWith("_") ? want.substring(1) : "_" + want)) {
				found = f;
				break;
			}
		}
		if (found == null) {
			throw new Exception("function not found: " + want);
		}

		DecompInterface decomp = new DecompInterface();
		decomp.openProgram(currentProgram);
		DecompileResults res = decomp.decompileFunction(found, 120, monitor);
		if (res == null || !res.decompileCompleted() || res.getDecompiledFunction() == null) {
			String err = res == null ? "null result" : res.getErrorMessage();
			throw new Exception("decompile failed: " + err);
		}
		String code = res.getDecompiledFunction().getC();
		try (PrintWriter w = new PrintWriter(new FileWriter(outPath))) {
			w.println("function " + found.getName() + " @ " + found.getEntryPoint());
			w.println();
			w.print(code);
		}
		println("wrote " + outPath);
	}
}
