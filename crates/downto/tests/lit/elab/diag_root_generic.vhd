-- A generic of the root has its value from the host, or else its default
-- (LRM 14.2, 6.5.6.2); without either it is DT0432 at the generic. What
-- depends on it is unknown and is not reported.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : ?
-- CHECK-NEXT:   generic mode : mode_t = idle
-- CHECK-NEXT:   generic delay : time = 1000000 fs
-- CHECK-NEXT:   generic tag : string(1 to 4) = "none" (1 to 4)
-- CHECK-NEXT:   generic flag : boolean = false
-- CHECK-NEXT:   generic ch : character = 'a'
-- CHECK-NEXT:   generic w : ?
-- CHECK-NEXT:   port d : in ?
-- CHECK-NEXT:   port q : out ?
-- CHECK-NEXT:   signal s : ?
-- CHECK-NEXT: t.vhd:123..131: error[DT0432]: generic n of the root has no default and no value is given (LRM 6.5.6.2) (in instance :top)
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
