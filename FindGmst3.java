// FindGmst3.java — walk the static GameSetting table in .data
// (12-byte entries {namePtr, typePtr=0x00db3a94, value}) from a seed entry,
// emit name -> valueAddress TSV, and for requested names list code
// references to the value address (consumer functions).
// Args: <tableOut> <seedEntryHex> <consumersOut> <name1> [name2 ...]
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.ArrayList;
import java.util.List;

public class FindGmst3 extends GhidraScript {
    static final long TYPE_PTR = 0x00db3a94L;

    long u32(Memory mem, Address a) throws Exception {
        byte[] b = new byte[4];
        mem.getBytes(a, b);
        return (b[0] & 0xffL) | ((b[1] & 0xffL) << 8) | ((b[2] & 0xffL) << 16) | ((b[3] & 0xffL) << 24);
    }

    String readStr(Memory mem, Address a) throws Exception {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < 128; i++) {
            int c = mem.getByte(a.add(i)) & 0xff;
            if (c == 0) break;
            sb.append((char) c);
        }
        return sb.toString();
    }

    boolean isEntry(Memory mem, Address a) throws Exception {
        long namePtr = u32(mem, a);
        long typePtr = u32(mem, a.add(4));
        return typePtr == TYPE_PTR && namePtr > 0x00d00000L && namePtr < 0x01000000L;
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        String tableOut = args[0];
        long seed = Long.parseLong(args[1].replace("0x", ""), 16);
        String consumersOut = args[2];
        List<String> wanted = new ArrayList<>();
        for (int i = 3; i < args.length; i++) wanted.add(args[i]);

        Memory mem = currentProgram.getMemory();
        AddressSpaceExt ext = new AddressSpaceExt();
        Address seedAddr = currentProgram.getAddressFactory().getDefaultAddressSpace().getAddress(seed);

        // walk down then up from seed
        Address start = seedAddr;
        while (isEntry(mem, start.subtract(12))) start = start.subtract(12);
        Address end = seedAddr;
        while (isEntry(mem, end.add(12))) end = end.add(12);

        PrintWriter t = new PrintWriter(new FileWriter(tableOut));
        java.util.Map<String, Address> valueAddr = new java.util.HashMap<>();
        int count = 0;
        for (Address a = start; a.compareTo(end) <= 0; a = a.add(12)) {
            long namePtr = u32(mem, a);
            Address np = currentProgram.getAddressFactory().getDefaultAddressSpace().getAddress(namePtr);
            String name = readStr(mem, np);
            long valBits = u32(mem, a.add(8));
            float val = Float.intBitsToFloat((int) valBits);
            t.println(name + "\t" + a.add(8) + "\t" + val);
            valueAddr.put(name, a.add(8));
            count++;
        }
        t.close();
        println("table entries: " + count + " range " + start + ".." + end);

        PrintWriter c = new PrintWriter(new FileWriter(consumersOut));
        for (String name : wanted) {
            Address va = valueAddr.get(name);
            c.println("=== CONSUMERS of " + name + " (value @ " + va + ")");
            if (va == null) { c.println("  (not in table)"); continue; }
            ReferenceIterator refs = currentProgram.getReferenceManager().getReferencesTo(va);
            java.util.Set<String> seen = new java.util.TreeSet<>();
            while (refs.hasNext()) {
                Reference r = refs.next();
                Address from = r.getFromAddress();
                Function fn = currentProgram.getFunctionManager().getFunctionContaining(from);
                String key = (fn == null ? "?" : fn.getEntryPoint().toString()) + " ref@" + from + " " + r.getReferenceType();
                if (seen.add(key)) c.println("  " + key + (fn == null ? "" : " " + fn.getName()));
            }
            if (seen.isEmpty()) c.println("  (no references)");
            c.flush();
        }
        c.close();
        println("DONE");
    }

    static class AddressSpaceExt { }
}
