-- Targets that the assignments allow (LRM 10.5.2.1, 10.6.2.1, 6.5.2):
-- signals, ports of mode out, buffer and inout, elements, slices and
-- aliases of signals for signal assignments; variables, parameters of
-- mode out and inout, elements and aliases of variables and objects
-- designated by access values for variable assignments; a port of mode in
-- for a force and release of mode in, the default for it (LRM 10.5.2.1).
-- The conditional and selected forms take the same targets.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
  port (o : out bit; b : buffer bit; io : inout bit; i : in bit);
end;
architecture a of e is
  type rec is record f : bit; end record;
  type ptr is access integer;
  signal s : bit;
  signal r : rec;
  signal v4 : bit_vector(3 downto 0);
  alias sa : bit is v4(0);
  procedure p (variable x : out integer; variable y : inout integer; signal z : out bit) is
  begin
    x := 1;
    y := y + 1;
    z <= '1';
  end procedure;
begin
  process
    variable v : integer;
    variable w : bit_vector(3 downto 0);
    variable q : ptr;
    alias va : bit is w(1);
  begin
    s <= '1';
    o <= '0';
    b <= '1';
    io <= '0';
    r.f <= '1';
    v4(1 downto 0) <= "01";
    sa <= '1';
    v := 1;
    w(0) := '1';
    va := '0';
    q := new integer'(1);
    q.all := 2;
    s <= '0' when v = 1 else '1';
    with v select s <= '0' when 0, '1' when others;
    v := 1 when s = '1' else 2;
    with s select v := 0 when '0', 1 when others;
    i <= force '1';
    i <= release;
    wait;
  end process;
end;
