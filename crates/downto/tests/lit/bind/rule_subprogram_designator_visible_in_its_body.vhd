-- A subprogram's designator is visible in its own body, so recursion resolves
-- to the subprogram (LRM 4.2, 12.2).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: 110..111 n -> work.e(a).fact.n@parameter
-- CHECK: 160..161 n -> work.e(a).fact.n@parameter
-- CHECK: 164..168 fact -> work.e(a).fact@function
-- CHECK: 169..170 n -> work.e(a).fact.n@parameter
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  function fact (n : natural) return natural is
  begin
    if n = 0 then
      return 1;
    end if;
    return n * fact(n - 1);
  end function;
begin
end architecture;
