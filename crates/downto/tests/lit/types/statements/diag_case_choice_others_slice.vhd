-- A slice as a case selector gives an aggregate with others its index
-- range only when the slice's prefix is itself a selector that gives one
-- (LRM 9.3.3.3 j). The object p.all designates takes its range from its
-- allocator, and a parameter of an unconstrained array subtype from its
-- actual, so neither is such a prefix. GHDL 6.1.0 rejects both; NVC 1.23.1
-- accepts both. stmt_case_choice_others_slice.vhd
-- is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:185..200: error[DT0319]: the index range of an aggregate with others is not determined here: a slice gives its range only when its prefix does, and bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:412..427: error[DT0319]: the index range of an aggregate with others is not determined here: a slice gives its range only when its prefix does, and the object a dereference designates takes its index range from its allocator: bit_vector has no index constraint
-- CHECK-NOT: error
-- FILE: t.vhd
entity c is
end entity;
architecture a of c is
  type vec_ptr is access bit_vector;
  procedure pr(x : bit_vector) is
    variable n : integer;
  begin
    case x(0 to 1) is
      when (others => '0') => n := 0;
      when others => n := 1;
    end case;
  end procedure;
begin
  process
    variable p : vec_ptr := new bit_vector'("0000");
    variable n : integer;
  begin
    case p.all(0 to 1) is
      when (others => '0') => n := 0;
      when others => n := 1;
    end case;
    wait;
  end process;
end architecture;
