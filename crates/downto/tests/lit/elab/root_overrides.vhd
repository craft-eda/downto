-- Values of root generics from the host (LRM 14.2): -g NAME=VALUE, with a
-- name in any case and a scalar in the form 'VALUE reads (16.2.2), a
-- physical value also without the space before its unit, and an array of
-- characters as its characters. A generic left out takes its default. The
-- ports of the root are associated by the host, so an unconstrained one has
-- no index ranges here.
-- RUN: downto elab --top work.top -g n=3 -g MODE=Fast -g delay=10ns -g tag=abc -g flag=true -g w=101 t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : positive = 3
-- CHECK-NEXT:   generic mode : mode_t = fast
-- CHECK-NEXT:   generic delay : time = 10000000 fs
-- CHECK-NEXT:   generic tag : string(1 to 3) = "abc" (1 to 3)
-- CHECK-NEXT:   generic flag : boolean = true
-- CHECK-NEXT:   generic ch : character = 'a'
-- CHECK-NEXT:   generic w : bit_vector(2 downto 0) = "101" (2 downto 0)
-- CHECK-NEXT:   port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:   port q : out ?
-- CHECK-NEXT:   signal s : bit_vector(5 downto 0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package defs is
  type mode_t is (idle, fast, slow);
end package;
use work.defs.all;
entity top is
  generic (
    n     : positive;
    mode  : mode_t := idle;
    delay : time := 1 ns;
    tag   : string := "none";
    flag  : boolean := false;
    ch    : character := 'a';
    w     : bit_vector(n - 1 downto 0) := (others => '0'));
  port (d : in bit_vector(n - 1 downto 0); q : out bit_vector);
end entity;
architecture rtl of top is
  signal s : bit_vector(n * 2 - 1 downto 0);
begin
end architecture;
