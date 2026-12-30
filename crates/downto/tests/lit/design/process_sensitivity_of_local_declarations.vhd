-- The names `all` stands for go by what the subprograms that read them declare,
-- as they hold in every call: a constant with a locally static value, the
-- length of a subtype and an alias, also of a subprogram around them and of the
-- process (DS-9, LRM 6.6.2, 8.1, 9.4.2). A value that the call elaborates ends
-- the longest static prefix (9.4.3, 14.6).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: unknown
-- CHECK: process p0 in block 0: process on v(2), v at
-- CHECK: process p1 in block 0: process on v(4), v as type {{[0-9]+}}(1) at
-- CHECK: process p2 in block 0: process on v(3), v(5) at
-- CHECK: process p3 in block 0: process on v as type {{[0-9]+}}(1), u as type {{[0-9]+}}(1) at
-- CHECK-NOT: unknown
-- FILE: t.vhd
entity top is
  generic (n : natural := 3);
  port (v, u : in bit_vector(0 to 7); y : out bit_vector(0 to 3));
end entity;
architecture rtl of top is
  impure function by_constant return bit is
    constant k : natural := 2;
    constant j : natural := n;
  begin
    return v(k) xor v(j);
  end function;
  impure function by_length return bit is
    subtype st is bit_vector(0 to n);
    alias w : bit_vector(7 downto 0) is v;
  begin
    return v(st'length) xor w(1);
  end function;
  impure function by_alias return bit is
    alias w : bit_vector(7 downto 0) is v;
    alias z : bit is w(1);
  begin
    return z;
  end function;
begin
  p0 : process (all) begin y(0) <= by_constant; end process;
  p1 : process (all) begin y(1) <= by_length; end process;
  p2 : process (all)
    constant k : natural := n;
    impure function outer return bit is
      constant j : natural := 5;
      impure function inner return bit is begin return v(k) xor v(j); end function;
    begin
      return inner;
    end function;
  begin
    y(2) <= outer;
  end process;
  p3 : process (all)
    alias w : bit_vector(7 downto 0) is u;
    impure function own return bit is begin return w(1); end function;
  begin
    y(3) <= by_alias xor own;
  end process;
end architecture;
