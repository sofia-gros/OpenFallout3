// FindGmst.java — locate GMST name strings, the data referencing them,
// and dump surrounding memory to reveal the GameSetting storage layout.
// Args: <outputPath> <name1> [name2 ...]
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.HashSet;
import java.util.Set;

public class FindGmst extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            println("usage: FindGmst <outputPath> <name...>");
            return;
        }
        PrintWriter out = new PrintWriter(new FileWriter(args[0]));
        Set<String> wanted = new HashSet<>();
        for (int i = 1; i < args.length; i++) wanted.add(args[i]);

        Memory mem = currentProgram.getMemory();
        DataIterator it = currentProgram.getListing().getDefinedData(true);
        int found = 0;
        while (it.hasNext()) {
            Data d = it.next();
            Object v = d.getValue();
            if (v == null) continue;
            String s = v.toString();
            if (!wanted.contains(s)) continue;
            found++;
            Address strAddr = d.getAddress();
            out.println("=== STRING " + s + " @ " + strAddr);
            ReferenceIterator refs = currentProgram.getReferenceManager().getReferencesTo(strAddr);
            int nref = 0;
            while (refs.hasNext()) {
                Reference r = refs.next();
                nref++;
                Address from = r.getFromAddress();
                out.println("  ref from " + from + " type=" + r.getReferenceType());
                // dump 80 bytes starting 16 before the ref site
                try {
                    Address base = from.subtract(16);
                    byte[] buf = new byte[80];
                    mem.getBytes(base, buf);
                    for (int row = 0; row < 5; row++) {
                        StringBuilder sb = new StringBuilder();
                        sb.append("    ").append(base.add(row * 16)).append(": ");
                        for (int k = 0; k < 4; k++) {
                            int o = row * 16 + k * 4;
                            int dw = (buf[o] & 0xff) | ((buf[o + 1] & 0xff) << 8)
                                   | ((buf[o + 2] & 0xff) << 16) | ((buf[o + 3] & 0xff) << 24);
                            float fv = Float.intBitsToFloat(dw);
                            sb.append(String.format("%08x(%s) ", dw,
                                (fv != 0 && Math.abs(fv) > 1e-6 && Math.abs(fv) < 1e7)
                                    ? String.format("%.4g", fv) : ".."));
                        }
                        out.println(sb.toString());
                    }
                } catch (Exception e) {
                    out.println("    (dump failed: " + e.getMessage() + ")");
                }
            }
            if (nref == 0) out.println("  (no references)");
            out.flush();
        }
        out.println("FOUND " + found + " strings");
        out.close();
        println("DONE");
    }
}
