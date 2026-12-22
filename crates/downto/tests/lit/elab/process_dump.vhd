-- Each process and each statement equivalent to one (LRM 11.1, 14.5.5) is
-- a process of its block: under its label, or else the implicit label
-- that counts the process statements of the block (19.4.2.3), from the
-- entity's statements on into the architecture's and anew in a block or
-- generated block. The line under it gives its sensitivity: the list of a
-- process (11.3), `all` with the set the rule of 11.3 builds, the signals
-- of a concurrent assignment, assertion or procedure call (11.4 to 11.6),
-- each once, and GUARD for a guarded assignment. Then the longest static
-- prefix of each target it drives (8.1, 14.7.2), a static index of a
-- generate parameter among them.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   port clk : in bit
-- CHECK-NEXT:   port q : out bit_vector(3 downto 0)
-- CHECK-NEXT:   signal a : bit
-- CHECK-NEXT:   signal b : bit
-- CHECK-NEXT:   signal c : bit
-- CHECK-NEXT:   signal g : bit
-- CHECK-NEXT:   signal h : bit
-- CHECK-NEXT:   signal v : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal w : bit_vector(3 downto 0)
-- CHECK-NEXT:   blk: block
-- CHECK-NEXT:     signal guard : boolean
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity a, guard
-- CHECK-NEXT:       drives v(0)
-- CHECK-NEXT:     inner: process
-- CHECK-NEXT:   gen(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity clk
-- CHECK-NEXT:       drives w(0)
-- CHECK-NEXT:   gen(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity clk
-- CHECK-NEXT:       drives w(1)
-- CHECK-NEXT:   watch: postponed assertion
-- CHECK-NEXT:     sensitivity clk
-- CHECK-NOT: ,
-- CHECK-NEXT:   listed: process
-- CHECK-NEXT:     sensitivity clk, a
-- CHECK-NEXT:     drives b
-- CHECK-NEXT:   every: process
-- CHECK-NEXT:     sensitivity all: clk, a, b
-- CHECK-NEXT:     drives v(1)
-- CHECK-NEXT:   waits: process
-- CHECK-NEXT:     drives v(3 downto 2)
-- CHECK-NEXT:   _p4: assignment
-- CHECK-NEXT:     sensitivity v, a
-- CHECK-NEXT:     drives q
-- CHECK-NEXT:   _p5: assignment
-- CHECK-NEXT:     sensitivity b, a
-- CHECK-NEXT:     drives g
-- CHECK-NEXT:   _p6: call
-- CHECK-NEXT:     sensitivity a, h
-- CHECK-NEXT:     drives h
-- CHECK-NEXT:   _p7: postponed assertion
-- CHECK-NEXT:     sensitivity v
-- CHECK-NEXT:   _p8: assignment
-- CHECK-NEXT:     sensitivity clk
-- CHECK-NEXT:     drives c
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  port (clk : in bit; q : out bit_vector(3 downto 0));
begin
  watch : postponed assert clk = '0' or clk = '1';
end entity;
architecture rtl of top is
  signal a, b, c, g, h : bit;
  signal v, w : bit_vector(3 downto 0);
  procedure pulse (signal s : in bit; signal o : out bit) is
  begin
    o <= s;
  end procedure;
begin
  listed : process (clk, a) is
  begin
    b <= a;
  end process;
  every : process (all) is
  begin
    if clk = '1' then
      v(1) <= a xor b;
    end if;
  end process;
  waits : process is
  begin
    wait on a;
    v(3 downto 2) <= "00";
  end process;
  q <= v when a = '1' else "0000";
  with b select g <= a when '1', '0' when others;
  pulse(a, h);
  postponed assert v /= "1111";
  blk : block (clk = '1') is
  begin
    v(0) <= guarded a;
    inner : process is begin wait; end process;
  end block;
  gen : for i in 0 to 1 generate
    w(i) <= clk;
  end generate;
  c <= clk;
end architecture;
