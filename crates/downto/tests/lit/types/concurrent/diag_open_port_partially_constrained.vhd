-- A port of a mode other than in that is left open needs a fully
-- constrained subtype (LRM 6.5.6.3); a partially constrained one, with an
-- index range or an element left open, is not (LRM 5.1). That holds for
-- the subtype a generic type actual gives the port, written as a name
-- (u1, u4) or as an indication (u2, u3), for a component port (u5) and for
-- an entity port (u6). A port of a fully constrained subtype (u7 to u11),
-- or of mode in with a default (u12), may be left open.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:966..967: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:1048..1049: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:1127..1128: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:1195..1196: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:1227..1228: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:1274..1275: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:1285..1286: error[DT0367]: port r of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
  generic (type t);
  port (q : out t);
end;
architecture a of leaf is
begin
end;
entity lin is
  generic (type t; constant d : t);
  port (q : in t := d);
end;
architecture a of lin is
begin
end;
package pp is
  type ok is array (natural range <>) of bit_vector;
  type rec2 is record
    f : bit_vector;
    g : bit;
  end record;
  subtype pc is ok(0 to 1)(open);
  subtype pf is ok(0 to 1)(0 to 3);
  subtype rp is rec2(f(open));
  subtype rc is rec2(f(0 to 3));
end;
use work.pp.all;
entity plain is
  port (q : out pc; r : out rp; s : out pf);
end;
architecture a of plain is
begin
end;
use work.pp.all;
entity top is
end;
architecture a of top is
  component c2 is
    port (q : out pc);
  end component;
  component c3 is
    port (q : out pf);
  end component;
  constant kf : pf := (others => (others => '0'));
begin
  -- Partially constrained: an index range or an element left open.
  u1 : entity work.leaf generic map (t => pc) port map (q => open);
  u2 : entity work.leaf generic map (t => ok(0 to 1)(open)) port map (q => open);
  u3 : entity work.leaf generic map (t => rec2(f(open))) port map (q => open);
  u4 : entity work.leaf generic map (t => rp) port map (q => open);
  u5 : c2 port map (q => open);
  u6 : entity work.plain port map (q => open, r => open, s => open);
  -- Fully constrained, or of mode in with a default.
  u7 : entity work.leaf generic map (t => pf) port map (q => open);
  u8 : entity work.leaf generic map (t => ok(0 to 1)(0 to 3)) port map (q => open);
  u9 : entity work.leaf generic map (t => rec2(f(0 to 3))) port map (q => open);
  u10 : entity work.leaf generic map (t => rc) port map (q => open);
  u11 : c3 port map (q => open);
  u12 : entity work.lin generic map (t => pf, d => kf) port map (q => open);
end;
