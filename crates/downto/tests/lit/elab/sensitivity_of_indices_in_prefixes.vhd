-- In a selected name or a slice name of a signal the rule of LRM 10.2 leaves
-- out the index expressions of the prefix. The process waits for the signals in
-- them too, which the dump gives after the set of the text (decision 0073).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: element: assignment
-- CHECK-NEXT: sensitivity mem; also i
-- CHECK: every: process
-- CHECK-NEXT: sensitivity all: mem; also i
-- CHECK: indexed: assignment
-- CHECK-NEXT: sensitivity mem, i, j
-- CHECK-NOT: also
-- CHECK: slice: assignment
-- CHECK-NEXT: sensitivity row, mem, j, k; also i
-- CHECK: nested: assignment
-- CHECK-NEXT: sensitivity mem; also i
-- CHECK: actual: assignment
-- CHECK-NEXT: sensitivity other; also j
-- CHECK: called: call
-- CHECK-NEXT: sensitivity mem, q(5); also i
-- CHECK: asserted: assertion
-- CHECK-NEXT: sensitivity mem; also i
-- CHECK-NEXT: length: assignment
-- CHECK-NEXT: sensitivity mem
-- CHECK-NOT: also
-- CHECK: both: assignment
-- CHECK-NEXT: sensitivity mem, j, i, c
-- CHECK-NOT: also
-- CHECK: target: assignment
-- CHECK-NEXT: sensitivity mem, c; also l
-- FILE: t.vhd
entity top is
  port (i, j, k, l : in integer range 0 to 3; c : in bit; q : out bit_vector(0 to 6);
        y : out bit_vector(3 downto 0); n : out integer; z : out bit_vector(0 to 1));
end entity;
architecture rtl of top is
  type rec is record d : bit; s : bit_vector(3 downto 0); k : integer range 0 to 3; end record;
  type recs is array (0 to 3) of rec;
  type rows is array (0 to 3) of bit_vector(3 downto 0);
  signal mem : recs;
  signal row : rows;
  alias other : recs is mem;
  function pass(b : bit) return bit is begin return b; end function;
  procedure copy(b : in bit; signal o : out bit) is begin o <= b; end procedure;
begin
  element : q(0) <= mem(i).d;
  every : process (all) begin q(1) <= mem(i).d; end process;
  -- The text has each index of an indexed name.
  indexed : q(2) <= mem(i).s(j);
  slice : y <= row(i)(3 downto 1) & mem(j).s(k);
  nested : q(3) <= mem(mem(i).k).d;
  actual : q(4) <= pass(other(j).d);
  called : copy(mem(i).d, q(5));
  asserted : assert mem(i).d = '0';
  -- Only the index range of the prefix is looked at.
  length : n <= mem(i).s'length;
  -- The set has i by the condition, and j once.
  both : q(6) <= mem(i).d and mem(j).d and mem(j).s(0) when i = 1 else c;
  target : z(mem(l).k mod 2) <= c;
end architecture;
