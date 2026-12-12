import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.listing.Data;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;

public class DumpRegion extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        long start = Long.parseLong(args[0], 16);
        long end = Long.parseLong(args[1], 16);
        Memory mem = currentProgram.getMemory();
        Address a = toAddr(start);
        while (a.getOffset() < end) {
            int v = mem.getInt(a);
            String extra = "";
            if (v > 0x400000 && v < 0x2000000) {
                Data d = getDataAt(toAddr(v));
                if (d != null) {
                    Object val = d.getValue();
                    if (val != null) extra = " -> " + val.toString();
                }
            }
            // float interpretation
            float f = Float.intBitsToFloat(v);
            println(String.format("%08x: %08x  f=%s%s", a.getOffset(), v & 0xffffffffL, f, extra));
            a = a.add(4);
        }
        println("DONE");
    }
}
