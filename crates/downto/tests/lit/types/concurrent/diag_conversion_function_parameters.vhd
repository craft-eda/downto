-- A conversion function of a formal part has a single parameter (LRM 6.5.7.1).
-- In an actual part a call with several is an expression.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0368]: the formal part of port o calls a function with more than one parameter: a conversion function has a single one (LRM 6.5.7.1)
-- FILE: t.vhd
entity leaf is
  port (o : out bit; i : in bit);
end entity;
architecture rtl of leaf is begin end architecture;
entity top is
end entity;
architecture rtl of top is
  function one (b : bit) return bit is begin return b; end function;
  function two (b : bit; c : bit := '0') return bit is begin return b or c; end function;
  signal a, b : bit;
begin
  x : entity work.leaf port map (one(o) => a, i => two(b));
  y : entity work.leaf port map (two(o) => b, i => one(a));
end architecture;
