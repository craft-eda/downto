-- The names `all` stands for have the signals of the package instance whose
-- subprogram the process calls, with the values of its generics, and those that
-- the actual of a formal generic subprogram reads (DS-9, LRM 4.9, 6.5.6.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: unknown
-- CHECK: signal own of work.top(rtl).p1 :
-- CHECK: signal own of work.top(rtl).p2 :
-- CHECK: process a in block 0: process on own(1) at
-- CHECK: process b in block 0: process on own(2) at
-- CHECK: process c in block 0: process on own(1), own(2) at
-- CHECK: process d in block 0: process on s(5) at
-- CHECK: process e in block 0: process on s(6) at
-- CHECK-NOT: unknown
-- FILE: t.vhd
package gp is
  generic (n : integer; impure function f return bit);
  signal own : bit_vector(0 to 7);
  impure function gen return bit;
  impure function call return bit;
end package;
package body gp is
  impure function gen return bit is begin return own(n); end function;
  impure function call return bit is begin return f; end function;
end package body;
entity top is
  port (s : in bit_vector(0 to 7); y : out bit_vector(0 to 4));
end entity;
architecture rtl of top is
  impure function five return bit is begin return s(5); end function;
  impure function six return bit is begin return s(6); end function;
  package p1 is new work.gp generic map (n => 1, f => five);
  package p2 is new work.gp generic map (n => 2, f => six);
begin
  a : process (all) begin y(0) <= p1.gen; end process;
  b : process (all) begin y(1) <= p2.gen; end process;
  c : process (all) begin y(2) <= p1.gen xor p2.gen; end process;
  d : process (all) begin y(3) <= p1.call; end process;
  e : process (all) begin y(4) <= p2.call; end process;
end architecture;
