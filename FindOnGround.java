// FindOnGround.java — resolve a bhk character-state class vtable via MSVC RTTI
// (type descriptor -> complete object locator -> vtable) and decompile the
// state update/change functions. Args: <outputPath> <className1> [className2 ...]
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.ArrayList;
import java.util.List;

public class FindOnGround extends GhidraScript {
    Memory mem;
    PrintWriter out;
    DecompInterface decomp;

    long u32(Address a) throws Exception {
        byte[] b = new byte[4];
        mem.getBytes(a, b);
        return (b[0] & 0xffL) | ((b[1] & 0xffL) << 8) | ((b[2] & 0xffL) << 16) | ((b[3] & 0xffL) << 24);
    }

    List<Address> findAll(byte[] pat) throws Exception {
        List<Address> hits = new ArrayList<>();
        Address start = mem.getMinAddress();
        while (start != null) {
            Address hit = mem.findBytes(start, pat, null, true, monitor);
            if (hit == null) break;
            hits.add(hit);
            start = hit.add(1);
        }
        return hits;
    }

    List<Address> findDword(long value) throws Exception {
        byte[] pat = new byte[] { (byte) value, (byte) (value >> 8), (byte) (value >> 16), (byte) (value >> 24) };
        return findAll(pat);
    }

    void decompileAndPrint(Address entry, String label) {
        Function fn = getFunctionContaining(entry);
        out.println("  --- " + label + " @ " + entry + (fn != null ? " fn=" + fn.getName() + " entry=" + fn.getEntryPoint() : " (no function)"));
        if (fn == null) return;
        try {
            DecompileResults res = decomp.decompileFunction(fn, 120, monitor);
            if (res != null && res.getDecompiledFunction() != null) {
                out.println(res.getDecompiledFunction().getC());
            } else {
                out.println("  (decompile failed)");
            }
        } catch (Exception e) {
            out.println("  (decompile exception: " + e + ")");
        }
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        out = new PrintWriter(new FileWriter(args[0]));
        mem = currentProgram.getMemory();
        decomp = new DecompInterface();
        decomp.openProgram(currentProgram);

        for (int ai = 1; ai < args.length; ai++) {
            String name = args[ai];
            out.println("===== CLASS " + name);
            byte[] pat = (name + "\0").getBytes("ASCII");
            List<Address> strHits = findAll(pat);
            out.println("string hits: " + strHits);
            for (Address strAddr : strHits) {
                Address td = strAddr.subtract(8);
                out.println("type descriptor candidate @ " + td);
                List<Address> tdRefs = findDword(td.getOffset());
                for (Address ref : tdRefs) {
                    // VC2005 x86 COL layout (20 bytes): sig(0) offset(4) cdOffset(8)
                    // pTypeDescriptor(12) pClassHierarchyDescriptor(16). No pSelf field.
                    Address col = ref.subtract(12);
                    try {
                        long sig = u32(col);
                        long off = u32(col.add(4));
                        out.println("  ref @" + ref + " COL@" + col + " sig=" + sig + " offset=" + off);
                        if (sig != 0 && sig != 1) continue;
                        // find vtable: dword pointing at COL sits at vtable-4
                        List<Address> colRefs = findDword(col.getOffset());
                        for (Address cref : colRefs) {
                            Address vtbl = cref.add(4);
                            out.println("  VTABLE @ " + vtbl + " (COL ptr at " + cref + ")");
                            for (int slot = 0; slot < 8; slot++) {
                                long entryVal = u32(vtbl.add(slot * 4));
                                Address entry = toAddr(entryVal);
                                Function fn = getFunctionContaining(entry);
                                out.println("    slot " + slot + " -> 0x" + Long.toHexString(entryVal)
                                        + (fn != null ? " " + fn.getName() : ""));
                            }
                            decompileAndPrint(toAddr(u32(vtbl.add(1 * 4))), "slot1 getType?");
                            decompileAndPrint(toAddr(u32(vtbl.add(2 * 4))), "slot2 update?");
                            decompileAndPrint(toAddr(u32(vtbl.add(3 * 4))), "slot3 change?");
                        }
                    } catch (Exception e) {
                        out.println("  (error reading COL: " + e + ")");
                    }
                }
            }
        }
        out.flush();
        out.close();
        decomp.dispose();
        println("FindOnGround done");
    }
}
