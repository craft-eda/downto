-- In a recursive call of a generic subprogram, a parameter has the type of its
-- generic, which no other type is (LRM 4.2.1, 6.5.3, 9.3.4).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0315]: no visible function g accepts u, integer
-- CHECK-NOT: error[DT0315]
-- FILE: t.vhd
entity e is
end entity;
architecture a of e is
  type u is (one, two);
  function g generic (type t) parameter (x : t; n : natural) return integer;
  function g generic (type t) parameter (x : t; n : natural) return integer is
  begin
    if n = 1 then return g(x, 0); end if;
    return g(one, n - 1);
  end function;
begin
end architecture;
