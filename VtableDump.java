import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.mem.Memory;

public class VtableDump extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        long base = Long.parseLong(args[0], 16);
        int count = Integer.parseInt(args[1]);
        Memory mem = currentProgram.getMemory();
        StringBuilder out = new StringBuilder();
        out.append(String.format("=== VTABLE @ %08x (%d slots)\n", base, count));
        for (int i = 0; i < count; i++) {
            Address slot = toAddr(base + (long) i * 4);
            long val = mem.getInt(slot) & 0xffffffffL;
            Function f = getFunctionAt(toAddr(val));
            out.append(String.format("  +0x%02x [%d] -> %08x %s\n", i * 4, i, val,
                    f == null ? "?" : f.getName()));
        }
        println(out.toString());
        println("DONE");
    }
}
