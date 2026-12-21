-- Aggregates with others for formals declared of a fully constrained
-- array subtype, and for a slice of an unconstrained formal (LRM 9.3.3.3
-- a). NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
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
  -- Others aggregates for formals of a fully constrained array subtype,
  -- and for slices of unconstrained formals (LRM 9.3.3.3 a).
  u1 : entity work.sub
    generic map (gv => "01", gc => (others => '1'))
    port map (v(1 downto 0) => (others => '1'), c => (others => '0'));
end;
