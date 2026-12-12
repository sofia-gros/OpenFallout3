// DumpVtable.java — dump N slots of a vtable and decompile selected slots.
// Args: <outputPath> <vtableHex> <numSlots> <decompileSlotCsv>
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.mem.Memory;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.HashSet;
import java.util.Set;

public class DumpVtable extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        PrintWriter out = new PrintWriter(new FileWriter(args[0]));
        Memory mem = currentProgram.getMemory();
        Address vtbl = toAddr(Long.parseLong(args[1], 16));
        int n = Integer.parseInt(args[2]);
        Set<Integer> want = new HashSet<>();
        if (args.length > 3 && !args[3].isEmpty()) {
            for (String s : args[3].split(",")) want.add(Integer.parseInt(s.trim()));
        }
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        for (int slot = 0; slot < n; slot++) {
            Address a = vtbl.add(slot * 4);
            byte[] b = new byte[4];
            mem.getBytes(a, b);
            long v = (b[0] & 0xffL) | ((b[1] & 0xffL) << 8) | ((b[2] & 0xffL) << 16) | ((b[3] & 0xffL) << 24);
            Address entry = toAddr(v);
            Function fn = getFunctionContaining(entry);
            out.println("slot " + slot + " -> 0x" + Long.toHexString(v)
                    + (fn != null ? " " + fn.getName() + " size=" + fn.getBody().getNumAddresses() : ""));
            if (want.contains(slot) && fn != null) {
                out.println("----- DECOMPILE slot " + slot + " " + fn.getName());
                try {
                    DecompileResults res = decomp.decompileFunction(fn, 180, monitor);
                    if (res != null && res.getDecompiledFunction() != null) {
                        out.println(res.getDecompiledFunction().getC());
                    } else {
                        out.println("(decompile failed)");
                    }
                } catch (Exception e) {
                    out.println("(exception " + e + ")");
                }
            }
        }
        out.flush();
        out.close();
        decomp.dispose();
        println("DumpVtable done");
    }
}
