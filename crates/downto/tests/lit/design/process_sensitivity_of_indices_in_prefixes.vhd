-- The signals in index expressions that the rule of LRM 10.2 leaves out, as they
-- are in the prefix of a selected name or a slice name, are a list of their own
-- beside the sensitivity of the process (DS-8, decision 0073).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-design 6
-- CHECK: process element in block 0: assignment on mem; also i at t.vhd:{{[0-9.]+}}
-- CHECK: process every in block 0: process on mem; also i at t.vhd:{{[0-9.]+}}
-- CHECK: process indexed in block 0: assignment on mem, i, j at t.vhd:{{[0-9.]+}}
-- CHECK: process slice in block 0: assignment on row, mem, j, k; also i at t.vhd:{{[0-9.]+}}
-- CHECK: process nested in block 0: assignment on mem; also i at t.vhd:{{[0-9.]+}}
-- CHECK: process actual in block 0: assignment on mem; also j at t.vhd:{{[0-9.]+}}
-- CHECK: process called in block 0: call on mem, q(5); also i at t.vhd:{{[0-9.]+}}
-- CHECK: process asserted in block 0: assertion on mem; also i at t.vhd:{{[0-9.]+}}
-- CHECK: process length in block 0: assignment on mem at t.vhd:{{[0-9.]+}}
-- CHECK: process both in block 0: assignment on mem, j, i, c at t.vhd:{{[0-9.]+}}
-- CHECK: process target in block 0: assignment on mem, c; also l at t.vhd:{{[0-9.]+}}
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
