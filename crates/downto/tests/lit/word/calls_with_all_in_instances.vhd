-- With `all` a process waits for the signals that the subprograms it calls in
-- package instances read, those of the actual of a formal generic subprogram
-- and those named by local constants and aliases among them (WS-5, LRM 4.9,
-- 11.3), so it is combinational.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: refused
-- CHECK: item 0: assign own :
-- CHECK: item 1: assign y(0) :
-- CHECK: item 2: assign y(1) :
-- CHECK: item 3: assign y(2) :
-- CHECK-NOT: DT0700
-- CHECK-NOT: refused
-- FILE: t.vhd
package gp is
  generic (n : integer; impure function f return bit);
  signal own : bit_vector(0 to 3);
  impure function gen return bit;
  impure function call return bit;
end package;
package body gp is
  impure function gen return bit is begin return own(n); end function;
  impure function call return bit is begin return f; end function;
end package body;
entity top is
  port (s : in bit_vector(0 to 3); y : out bit_vector(0 to 2));
end entity;
architecture rtl of top is
  impure function two return bit is begin return s(2); end function;
  impure function local return bit is
    constant k : natural := 1;
    alias w : bit_vector(3 downto 0) is s;
  begin
    return s(k) xor w(k);
  end function;
  package p is new work.gp generic map (n => 1, f => two);
begin
  p.own <= s;
  a : process (all) begin y(0) <= p.gen; end process;
  b : process (all) begin y(1) <= p.call; end process;
  c : process (all) begin y(2) <= local; end process;
end architecture;
