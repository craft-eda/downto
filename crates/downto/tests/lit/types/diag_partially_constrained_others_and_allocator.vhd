-- A subtype whose index range is given but whose element is left open is
-- partially constrained, not fully constrained (LRM 5.1), so it gives an
-- aggregate with others as the default of a port no index range (DT0319;
-- LRM 9.3.3.3 b), and an allocator of it, or of a record subtype that
-- leaves an element open, is DT0320 (LRM 9.3.7). The fully constrained
-- pf gives both (s, v2). GHDL 6.1.0 rejects the allocators and NVC 1.23.1
-- the default.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:370..386: error[DT0319]: the index range of an aggregate with others is not determined here: the subtype of pc here is not fully constrained
-- CHECK-NEXT: t.vhd:558..560: error[DT0320]: the subtype of an allocator must be fully constrained, and pc is not
-- CHECK-NEXT: t.vhd:594..596: error[DT0320]: the subtype of an allocator must be fully constrained, and rp is not
-- CHECK-NEXT: t.vhd:612..628: error[DT0320]: the subtype of an allocator must be fully constrained, and ok is not
-- CHECK-NOT: error
-- FILE: t.vhd
package pp is
  type ok is array (natural range <>) of bit_vector;
  type rec2 is record
    f : bit_vector;
    g : bit;
  end record;
  subtype pc is ok(0 to 1)(open);
  subtype pf is ok(0 to 1)(0 to 3);
  subtype rp is rec2(f(open));
  type apc is access pc;
  type apf is access pf;
  type arp is access rp;
end;
use work.pp.all;
entity dflt is
  port (q : in pc := (others => x"0"); s : in pf := (others => x"0"));
end;
architecture a of dflt is
begin
  process
    variable v1 : apc;
    variable v2 : apf;
    variable v3 : arp;
  begin
    v1 := new pc;
    v2 := new pf;
    v3 := new rp;
    v1 := new ok(0 to 1)(open);
    wait;
  end process;
end;
