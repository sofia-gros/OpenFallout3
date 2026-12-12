// FindGmst2.java — scan memory for GMST name-string addresses stored as
// little-endian dwords (pointer-table entries), dump surrounding layout.
// Args: <outputPath> <name1> [name2 ...]
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

public class FindGmst2 extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        PrintWriter out = new PrintWriter(new FileWriter(args[0]));
        List<String> names = new ArrayList<>();
        for (int i = 1; i < args.length; i++) names.add(args[i]);

        Memory mem = currentProgram.getMemory();
        Map<String, Address> addrByName = new HashMap<>();
        DataIterator it = currentProgram.getListing().getDefinedData(true);
        while (it.hasNext()) {
            Data d = it.next();
            Object v = d.getValue();
            if (v == null) continue;
            String s = v.toString();
            if (names.contains(s)) addrByName.put(s, d.getAddress());
        }
        out.println("string addrs: " + addrByName);

        // build pattern set: dword value -> name
        Map<Integer, String> pat = new HashMap<>();
        for (Map.Entry<String, Address> e : addrByName.entrySet()) {
            pat.put((int) e.getValue().getOffset(), e.getKey());
        }

        for (MemoryBlock blk : mem.getBlocks()) {
            if (!blk.isInitialized()) continue;
            byte[] buf = new byte[(int) blk.getSize()];
            mem.getBytes(blk.getStart(), buf);
            for (int o = 0; o + 4 <= buf.length; o += 4) {
                int dw = (buf[o] & 0xff) | ((buf[o + 1] & 0xff) << 8)
                       | ((buf[o + 2] & 0xff) << 16) | ((buf[o + 3] & 0xff) << 24);
                String nm = pat.get(dw);
                if (nm == null) continue;
                Address hit = blk.getStart().add(o);
                out.println("=== PTR to " + nm + " @ " + hit + " (block " + blk.getName() + ")");
                // dump 12 dwords before and 20 after
                int start = Math.max(0, o - 48);
                for (int k = start; k < Math.min(buf.length - 3, o + 84); k += 4) {
                    int d2 = (buf[k] & 0xff) | ((buf[k + 1] & 0xff) << 8)
                           | ((buf[k + 2] & 0xff) << 16) | ((buf[k + 3] & 0xff) << 24);
                    float fv = Float.intBitsToFloat(d2);
                    String fvS = (fv != 0 && Math.abs(fv) > 1e-7 && Math.abs(fv) < 1e8)
                        ? String.format(" f=%.4g", fv) : "";
                    String mark = (k == o) ? " <== " + nm : "";
                    out.println(String.format("    %s: %08x%s%s", blk.getStart().add(k), d2, fvS, mark));
                }
                out.flush();
            }
        }
        out.close();
        println("DONE");
    }
}
