-- A package instance that reads the last of a long chain of constants reports
-- what the evaluation of the chain reads, and nothing for a declaration that
-- the chain only names in the right operand of a short-circuit operator whose
-- left operand decides the result (LRM 9.2.2). The assertion of the function
-- is reported once, where the constant that calls it is declared.
-- RUN: downto elab --top work.warns t.vhd 2>&1 | FileCheck %s
-- CHECK: constant c12 : integer = 13
-- CHECK-NOT: [DT
-- CHECK: warning[DT0412]: assertion violation of severity error: "seen", in the call of warn
-- CHECK-NOT: [DT
-- FILE: t.vhd
entity warns is
  generic (g : integer := 2);
end entity;
architecture a of warns is
  function fb(b : boolean) return integer is
  begin
    if b then
      return 1;
    end if;
    return 0;
  end function;
  function warn(x : integer) return integer is
  begin
    assert x = 0 report "seen" severity error;
    return x;
  end function;
  constant bad : integer := warn(5);
  constant c0 : integer := g;
  constant c1 : integer := c0 + fb(g = 0 and bad = 1);
  constant c2 : integer := c1 + 1;
  constant c3 : integer := c2 + 1;
  constant c4 : integer := c3 + 1;
  constant c5 : integer := c4 + 1;
  constant c6 : integer := c5 + 1;
  constant c7 : integer := c6 + 1;
  constant c8 : integer := c7 + 1;
  constant c9 : integer := c8 + 1;
  constant c10 : integer := c9 + 1;
  constant c11 : integer := c10 + 1;
  constant c12 : integer := c11 + 1;
  package gp is
    generic (k : integer);
    constant z : integer := k + c12;
    package inner is
      generic (m : integer);
    end package;
    package ii is new inner generic map (z);
  end package;
  package u1 is new gp generic map (k => 2);
begin
end architecture;
