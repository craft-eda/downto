-- For a formal of mode inout, a conversion function in the actual part
-- alone: the actual designator is t, and the text asks only that the types
-- agree in each direction of flow, which they do here; it asks for no
-- conversion in the formal part to pair with it (LRM 6.5.7.1). An
-- architecture named in an entity aspect is selected at elaboration, so
-- it need not be analysed yet (LRM 11.7.1, 7.3.2.2). NVC 1.23.1 rejects
-- both instances; GHDL 6.1.0 rejects the conversion.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  port (b : inout bit);
end;
architecture a of sub is
begin
end;
entity e is
end;
architecture a of e is
  function f (x : bit) return bit is
  begin
    return not x;
  end function;
  signal t : bit;
begin
  -- A conversion function in the actual part alone for a formal of mode
  -- inout: its actual designator is t (LRM 6.5.7.1).
  u1 : entity work.sub port map (b => f(t));
  -- An architecture that is not analysed is selected at elaboration
  -- (LRM 11.7.1, 7.3.2.2).
  u2 : entity work.sub(other) port map (b => t);
end;
