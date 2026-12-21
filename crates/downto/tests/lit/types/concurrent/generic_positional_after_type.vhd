-- Positional generic actuals after a generic type: the type declares no
-- other generics (LRM 6.5.3, 6.5.7.2). GHDL 6.1.0 accepts it; NVC 1.23.1
-- takes the second actual for an implicit "=" of the type and rejects it.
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
