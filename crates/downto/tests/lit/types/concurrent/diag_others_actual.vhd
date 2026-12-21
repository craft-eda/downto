-- An aggregate with others takes its index range from the formal it is
-- associated with in whole only when that formal is declared of a fully
-- constrained array subtype (LRM 9.3.3.3 a). NVC 1.23.1 and GHDL 6.1.0
-- reject all four aggregates.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:382..397: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:430..445: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:499..514: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:536..551: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  generic (gv : bit_vector; gc : bit_vector(1 downto 0));
  port (v : in bit_vector; c : in bit_vector(1 downto 0));
end;
architecture a of sub is
begin
end;
entity e is
end;
architecture a of e is
begin
  -- An others aggregate for a generic or port declared of an
  -- unconstrained array subtype, named and positional.
  u1 : entity work.sub
    generic map (gv => (others => '1'), gc => "00")
    port map (v => (others => '1'), c => "00");
  u2 : entity work.sub
    generic map ((others => '0'), "00")
    port map ((others => '0'), "00");
end;
