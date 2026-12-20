// Export decompiled pseudocode by entry address.
// Usage: ExportByAddress.java <outdir> <name=addr> [name=addr ...]
import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;

public class ExportByAddress extends GhidraScript {
	@Override
	public void run() throws Exception {
		String[] args = getScriptArgs();
		if (args.length < 2) {
			throw new Exception("need outdir and name=addr pairs");
		}
		File dir = new File(args[0]);
		if (!dir.isDirectory() && !dir.mkdirs()) {
			throw new Exception("cannot create " + args[0]);
		}
		DecompInterface decomp = new DecompInterface();
		decomp.openProgram(currentProgram);
		PrintWriter index = new PrintWriter(new FileWriter(new File(dir, "filter_index.txt")));
		for (int i = 1; i < args.length; i++) {
			String[] parts = args[i].split("=", 2);
			String name = parts[0];
			Address addr = currentProgram.getAddressFactory().getAddress(parts[1]);
			Function found = getFunctionAt(addr);
			if (found == null) {
				found = getFunctionContaining(addr);
			}
			if (found == null) {
				index.println("MISSING " + name + " @ " + parts[1]);
				continue;
			}
			File out = new File(dir, name + ".c");
			DecompileResults res = decomp.decompileFunction(found, 180, monitor);
			if (res == null || !res.decompileCompleted() || res.getDecompiledFunction() == null) {
				String err = res == null ? "null result" : res.getErrorMessage();
				index.println("FAIL " + name + " @ " + found.getEntryPoint() + " " + err);
				continue;
			}
			try (PrintWriter w = new PrintWriter(new FileWriter(out))) {
				w.println("function " + found.getName() + " @ " + found.getEntryPoint());
				w.println("requested " + name);
				w.println();
				w.print(res.getDecompiledFunction().getC());
			}
			index.println("OK " + name + " ghidra=" + found.getName() + " @ " + found.getEntryPoint());
			println("wrote " + out.getAbsolutePath());
		}
		index.close();
		decomp.dispose();
	}
}
