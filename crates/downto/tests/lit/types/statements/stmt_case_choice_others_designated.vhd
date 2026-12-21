-- A case selector p.all whose designated subtype constrains its index
-- range is the name of an object of that subtype, so an aggregate with
-- others among the choices takes that range (LRM 8.3, 9.3.3.3 j, 10.9).
-- NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.c entity t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity c is
end entity;
architecture a of c is
  subtype w is bit_vector(0 to 3);
  type w_ptr is access w;
  type c_ptr is access string(1 to 2);
begin
  process
    variable p : w_ptr := new w'("0000");
    variable q : c_ptr := new string'("ab");
    variable n : integer;
  begin
    case p.all is
      when (others => '0') => n := 0;
      when others => n := 1;
    end case;
    case (q.all) is
      when (others => 'a') => n := 0;
      when others => n := 1;
    end case;
    wait;
  end process;
end architecture;
