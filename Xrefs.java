import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;
import ghidra.program.model.listing.Function;

public class Xrefs extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        StringBuilder out = new StringBuilder();
        for (String hex : args) {
            Address a = toAddr(Long.parseLong(hex, 16));
            Function f = getFunctionAt(a);
            out.append("=== XREFS TO ").append(hex).append(" ").append(f == null ? "?" : f.getName()).append("\n");
            ReferenceIterator it = currentProgram.getReferenceManager().getReferencesTo(a);
            int n = 0;
            while (it.hasNext()) {
                Reference r = it.next();
                Function caller = getFunctionContaining(r.getFromAddress());
                out.append("  from ").append(String.format("%08x", r.getFromAddress().getOffset()))
                   .append(" in ").append(caller == null ? "?" : caller.getName() + "@" + String.format("%08x", caller.getEntryPoint().getOffset()))
                   .append(" type=").append(r.getReferenceType().getName()).append("\n");
                n++;
            }
            out.append("  total ").append(n).append("\n");
        }
        println(out.toString());
        println("DONE");
    }
}
