-- Actuals of the class their formal requires (LRM 4.2.2.1): signal names
-- for signal parameters, variable names and elements of variables for
-- variable parameters, a file for a file parameter, any expression for a
-- constant parameter.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
use std.textio.all;
entity e is
end;
architecture a of e is
  signal s : bit;
  signal t : bit_vector(1 downto 0);
  constant c : integer := 1;
  procedure ps (signal x : in bit; signal y : out bit) is begin y <= x; end procedure;
  procedure pv (variable x : inout integer; constant k : in integer) is begin x := k; end procedure;
  procedure pf (file f : text) is begin end procedure;
  procedure pc (k : integer; b : bit) is begin end procedure;
  file out_file : text;
begin
  process
    variable v : integer;
    type ivec is array (0 to 1) of integer;
    variable iv : ivec;
  begin
    ps(s, t(0));
    ps(x => t(1), y => s);
    pv(v, c + 1);
    pv(iv(0), 2);
    pf(out_file);
    pc(c * 2, s and t(0));
    wait;
  end process;
end;
