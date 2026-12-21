-- Positional generic actuals after a generic type. LRM 6.5.3 declares "="
-- and "/=" of the type implicitly as formal generic subprograms right after
-- it, but leaves open whether they take positions in a positional map
-- (LRM 6.5.7.2). downto, like GHDL 6.1.0, does not count them and accepts
-- the map; NVC 1.23.1 counts them, takes id for "=" and rejects it. The
-- reading is disputed (decision 0026).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.sub(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  generic (
    type t;
    function pick (x : t) return t;
    n : integer := 0
  );
end;
architecture a of sub is
begin
end;

entity e is
end;
architecture a of e is
  function id (x : integer) return integer is
  begin
    return x;
  end function;
begin
  u : entity work.sub generic map (integer, id, 3);
end;
