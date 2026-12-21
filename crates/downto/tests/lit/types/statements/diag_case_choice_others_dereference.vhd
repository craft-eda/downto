-- A case selector p.all names the object an access value designates. When
-- the designated subtype has no index constraint, the allocator gave the
-- object its index range, its subtype is not locally static, and an
-- aggregate with others among the choices has no index range (LRM 8.3,
-- 9.3.3.3 j, 10.9), in parentheses too. NVC 1.23.1 and GHDL 6.1.0 reject
-- both choices; stmt_case_choice_others_designated.vhd is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:296..311: error[DT0319]: the index range of an aggregate with others is not determined here: the object a dereference designates takes its index range from its allocator: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:397..412: error[DT0319]: the index range of an aggregate with others is not determined here: the object a dereference designates takes its index range from its allocator: string has no index constraint
-- CHECK-NOT: error
-- FILE: t.vhd
entity c is
end entity;
architecture a of c is
  type vec_ptr is access bit_vector;
  type str_ptr is access string;
begin
  process
    variable p : vec_ptr := new bit_vector'("0000");
    variable q : str_ptr := new string'("ab");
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
