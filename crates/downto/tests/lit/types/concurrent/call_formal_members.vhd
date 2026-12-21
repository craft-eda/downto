-- A parameter associated individually by its elements: the name at the
-- root of each formal part is the formal, also below an index (LRM
-- 6.5.7.1). GHDL 6.1.0 accepts it; NVC 1.23.1 does not support this form
-- of named parameter.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type rec is record
    v : bit_vector(1 downto 0);
    c : bit;
  end record;
  procedure take (r : in rec);
end package;
package body p is
  procedure take (r : in rec) is
  begin
  end procedure;
end package body;
use work.p.all;
entity e is
end;
architecture a of e is
begin
  process
  begin
    -- The formal r associated by its elements, one of them indexed.
    take(r.v(1) => bit'('1'), r.v(0) => bit'('0'), r.c => bit'('1'));
    wait;
  end process;
end;
