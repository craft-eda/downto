-- The subprograms a process is a parent of (LRM 4.3) can be methods of a
-- protected type, be declared in a package, an entity or a generated block, or
-- be instances: an instance reads what its uninstantiated subprogram does. The
-- set of `all` has the signals they read (11.3), those of a package too, though
-- a process with `all` cannot call a subprogram of another unit that reads one.
-- One of the entity of its architecture is accepted, but in strict mode.
-- RUN: not downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK:     inner: process
-- CHECK-NEXT:       sensitivity all: v(0), gs
-- CHECK:     inner: process
-- CHECK-NEXT:       sensitivity all: v(1), gs
-- CHECK:   packaged: process
-- CHECK-NEXT:     sensitivity all: ps(2), ps
-- CHECK:   methods: process
-- CHECK-NEXT:     sensitivity all: ps(1), ps(0)
-- CHECK:   header: process
-- CHECK-NEXT:     sensitivity all: a
-- CHECK:   instance: process
-- CHECK-NEXT:     sensitivity all: a, s
-- CHECK-NEXT:     drives y(4)
-- CHECK:   of_package: process
-- CHECK-NEXT:     sensitivity all: a
-- CHECK:   seen: process
-- CHECK-NEXT:     sensitivity all: inside
-- CHECK-NOT: sensitivity {{[a-km-z]}}
-- CHECK: error[DT0420]: function rd of package work.lib reads the signal ps,
-- CHECK: error[DT0420]: function r of package work.lib reads the signal ps,
-- CHECK: error[DT0420]: procedure m of package work.lib reads the signal ps,
-- CHECK-NOT: error
-- FILE: t.vhd
package lib is
  signal ps : bit_vector(0 to 3);
  impure function rd (i : integer) return bit;
  type prot is protected
    procedure m;
    impure function r return bit;
  end protected;
end package;
package body lib is
  constant c : integer := 2;
  impure function rd (i : integer) return bit is
  begin
    return ps(c) or ps(i);
  end function;
  type prot is protected body
    variable z : bit;
    procedure m is begin z := ps(0); end procedure;
    impure function r return bit is begin return ps(1); end function;
  end protected body;
end package body;
package gp is
  generic (type t);
  signal inside : bit;
  procedure given (signal z : in bit);
end package;
package body gp is
  procedure given (signal z : in bit) is
    variable k : bit;
  begin
    k := z;
  end procedure;
end package body;
use work.lib.all;
entity e is
  port (a : in bit; v : in bit_vector(0 to 7); y : out bit_vector(0 to 7));
  impure function ent return bit is begin return a; end function;
end entity;
architecture x of e is
  signal s : bit;
  shared variable sv : prot;
  procedure gen generic (type t) (signal z : in t; signal o : out bit) is
  begin
    o <= s;
  end procedure;
  procedure ins is new gen generic map (t => bit);
  package pi is new work.gp generic map (t => bit);
  impure function through return bit is begin return pi.inside; end function;
begin
  g : for j in 0 to 1 generate
    signal gs : bit;
    impure function f return bit is begin return v(j) or gs; end function;
  begin
    inner : process (all) begin y(j) <= f; end process;
  end generate;
  packaged : process (all) begin y(2) <= rd(1); end process;
  methods : process (all) begin y(3) <= sv.r; sv.m; end process;
  header : process (all) begin y(5) <= ent; end process;
  instance : process (all) begin ins(a, y(4)); end process;
  of_package : process (all) begin pi.given(a); end process;
  seen : process (all) begin y(6) <= through; end process;
end architecture;
