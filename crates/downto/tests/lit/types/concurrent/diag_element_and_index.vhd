-- A record element associated as a whole and through one of its indices,
-- in either order, is associated twice (LRM 6.5.7.1, 6.5.7.3). NVC 1.23.1
-- accepts both; GHDL 6.1.0 rejects the first and fails an assertion on
-- the second.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:422..428: error[DT0369]: port o is associated more than once (LRM 6.5.7.3)
-- CHECK-NEXT: t.vhd:492..495: error[DT0369]: port o is associated more than once (LRM 6.5.7.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type rec is record
    v : bit_vector(1 downto 0);
    c : bit;
  end record;
end package;
use work.p.all;
entity sub is
  port (o : out rec);
end;
architecture a of sub is
begin
end;
use work.p.all;
entity e is
end;
architecture a of e is
  signal t, c : bit;
  signal bv : bit_vector(1 downto 0);
begin
  -- A whole element and an index of it, in either order.
  u1 : entity work.sub port map (o.v => bv, o.v(0) => t, o.c => c);
  u2 : entity work.sub port map (o.v(0) => t, o.v => bv, o.c => c);
end;
