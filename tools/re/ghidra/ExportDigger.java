// Label resolved imports, re-run analysis, then decompile every function to a C file.
// Args: <iat.tsv> <out.c> [names.tsv]
// names.tsv: address<TAB>name[<TAB>comment] - our annotations (functions or globals).
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.address.*;
import ghidra.program.model.data.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;

public class ExportDigger extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        SymbolTable st = currentProgram.getSymbolTable();
        Listing listing = currentProgram.getListing();
        int labelled = 0;
        for (String line : Files.readAllLines(Paths.get(args[0]))) {
            String[] p = line.split("\t");
            if (p.length < 2) continue;
            Address a = toAddr(Long.decode(p[0]));
            String fn = p[1].substring(p[1].indexOf('!') + 1).replaceAll("[^A-Za-z0-9_]", "_");
            try {
                listing.clearCodeUnits(a, a.add(3), false);
                listing.createData(a, PointerDataType.dataType);
                st.createLabel(a, "IMP_" + fn, SourceType.USER_DEFINED);
                labelled++;
            } catch (Exception e) {
                println("label failed at " + a + ": " + e.getMessage());
            }
        }
        println("labelled imports: " + labelled);

        if (args.length > 2) {
            int named = 0;
            FunctionManager fm = currentProgram.getFunctionManager();
            for (String line : Files.readAllLines(Paths.get(args[2]))) {
                if (line.isBlank() || line.startsWith("#")) continue;
                String[] p = line.split("\t");
                Address a = toAddr(Long.decode(p[0]));
                try {
                    if (p[1].startsWith("fn_")) {
                        Function f = fm.getFunctionAt(a);
                        if (f == null) f = createFunction(a, p[1]);
                        if (f != null) f.setName(p[1], SourceType.USER_DEFINED);
                    } else {
                        st.createLabel(a, p[1], SourceType.USER_DEFINED).setPrimary();
                    }
                    if (p.length > 2) setPlateComment(a, p[2]);
                    named++;
                } catch (Exception e) {
                    println("name failed at " + a + ": " + e.getMessage());
                }
            }
            println("applied names: " + named);
        }

        // Re-analyse so calls through the labelled pointers get resolved.
        analyzeAll(currentProgram);

        DecompInterface di = new DecompInterface();
        di.openProgram(currentProgram);
        int n = 0;
        try (PrintWriter out = new PrintWriter(new FileWriter(args[1]))) {
            for (Function f : listing.getFunctions(true)) {
                if (monitor.isCancelled()) break;
                DecompileResults r = di.decompileFunction(f, 60, monitor);
                out.println("// ===== " + f.getName() + " @ " + f.getEntryPoint() + " =====");
                if (r != null && r.decompileCompleted()) {
                    out.println(r.getDecompiledFunction().getC());
                } else {
                    out.println("// decompile failed");
                }
                n++;
            }
        }
        println("decompiled functions: " + n);
    }
}
