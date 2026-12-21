-- A slice of an object whose subtype is locally static, or of the object
-- a dereference designates when the designated subtype is constrained,
-- with a locally static discrete range, gives an aggregate with others
-- its index range as a case selector (LRM 9.3.3.3 j). NVC 1.23.1 and GHDL
-- 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.c entity t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity c is
end entity;
architecture a of c is
  subtype word is bit_vector(0 to 3);
  type word_ptr is access word;
  signal s : word;
begin
  process (s)
    variable p : word_ptr := new word'("0000");
    variable n : integer;
  begin
    case s(0 to 1) is
      when (others => '0') => n := 0;
      when others => n := 1;
    end case;
    case p.all(0 to 1) is
      when (others => '0') => n := 0;
      when others => n := 1;
    end case;
  end process;
end architecture;
