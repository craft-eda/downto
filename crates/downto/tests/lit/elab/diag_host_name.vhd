-- A host value for a name that is no generic of the root is a usage error
-- of the host, exit status 2.
-- RUN: not --status 2 downto elab --top work.top -g n=3 -g width=4 t.vhd 2>&1 | FileCheck %s
-- CHECK: downto: the root has no generic width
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
