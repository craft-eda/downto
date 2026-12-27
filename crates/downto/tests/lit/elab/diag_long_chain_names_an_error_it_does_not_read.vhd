-- A package instance that reads the last of a long chain of constants reports
-- nothing for a declaration with an error that the chain only names: in the
-- right operand of a short-circuit operator whose left operand decides the
-- result (LRM 9.2.2), or in the prefix of 'LENGTH. Each error is reported
-- once, where the constant with it is declared.
-- RUN: not downto elab --top work.operand t.vhd 2>&1 | FileCheck %s
-- CHECK: constant c12 : integer = 13
-- CHECK-NOT: [DT
-- CHECK: error[DT0400]: value 5 is outside the range 0 to 3 of integer
-- CHECK-NOT: [DT
-- CHECK: error[DT0401]: value of length 3 does not match the length 2 of bit_vector
-- CHECK-NOT: [DT
-- FILE: t.vhd
entity operand is
  generic (g : integer := 2);
end entity;
architecture a of operand is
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
  constant bad : integer range 0 to 3 := 5;
  constant c0 : integer := g;
  constant c1 : integer := c0 + fb(false and bad = 1);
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
entity prefix is
  generic (g : integer := 2);
end entity;
architecture a of prefix is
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
  constant bad : bit_vector(0 to 1) := "000";
  constant c0 : integer := g;
  constant c1 : integer := c0 + bad'length;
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
