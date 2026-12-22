-- A host value that is no value of the generic's subtype is a usage error
-- of the host, exit status 2 (LRM 14.2).
-- RUN: not --status 2 downto elab --top work.top -g n=0 t.vhd 2>&1 | FileCheck %s
-- CHECK: downto: generic n=0: value 0 is outside the range 1 to 2147483647 of positive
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
