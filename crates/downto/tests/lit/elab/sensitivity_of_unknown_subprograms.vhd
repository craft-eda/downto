-- Where a process with `all` calls a subprogram whose reads are not known, its
-- set has an unknown after the names: for a foreign subprogram, and for a
-- signal that the instances of a generic subprogram do not share. A pure
-- function reads no signal declared outside it (LRM 4.3) and has no impure
-- actual where it is a generic (6.5.7.2), so it leaves the set known. So does a
-- formal generic subprogram and a signal of a generic package where the call is
-- in an instance of that, which gives the actual (4.9, 6.5.6.2).
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK:   foreign_procedure: process
-- CHECK-NEXT:     sensitivity all: a, ?
-- CHECK:   foreign_function: process
-- CHECK-NEXT:     sensitivity all: a
-- CHECK-NEXT:     drives
-- CHECK:   formal: process
-- CHECK-NEXT:     sensitivity all:
-- CHECK-NOT: ?
-- CHECK:   formal_pure: process
-- CHECK-NEXT:     sensitivity all: a
-- CHECK-NEXT:     drives
-- CHECK:   formal_impure: process
-- CHECK-NEXT:     sensitivity all: a
-- CHECK-NEXT:     drives
-- CHECK:   own_signal: process
-- CHECK-NEXT:     sensitivity all: inside, s
-- CHECK-NEXT:   index: process
-- CHECK-NEXT:     sensitivity all: v(1), ?
-- CHECK-NOT: sensitivity
-- FILE: t.vhd
package other is
  procedure fp (x : in bit);
  attribute foreign of fp : procedure is "fp";
  function ff (x : bit) return bit;
  attribute foreign of ff : function is "ff";
end package;
entity e is
  port (a : in bit; v : in bit_vector(0 to 7); y : out bit_vector(0 to 7));
end entity;
architecture x of e is
  signal s : bit;
  package gp is
    generic (procedure q; function f (x : bit) return bit;
             impure function g (x : bit) return bit);
    signal inside : bit;
    procedure calls;
    procedure calls_pure (signal o : out bit);
    procedure calls_impure (signal o : out bit);
    procedure reads;
  end package;
  package body gp is
    procedure calls is begin q; end procedure;
    procedure calls_pure (signal o : out bit) is begin o <= f(a); end procedure;
    procedure calls_impure (signal o : out bit) is begin o <= g(a); end procedure;
    procedure reads is
      variable k : bit;
    begin
      k := inside or s;
    end procedure;
  end package body;
  procedure nothing is begin null; end procedure;
  function id (x : bit) return bit is begin return x; end function;
  impure function id2 (x : bit) return bit is begin return x; end function;
  package pi is new gp generic map (q => nothing, f => id, g => id2);
  procedure gen generic (n : integer) is
    variable k : bit;
  begin
    k := v(n) or v(1);
  end procedure;
  procedure ins is new gen generic map (n => 1);
begin
  foreign_procedure : process (all) begin work.other.fp(a); end process;
  foreign_function : process (all) begin y(0) <= work.other.ff(a); end process;
  formal : process (all) begin pi.calls; end process;
  formal_pure : process (all) begin pi.calls_pure(y(1)); end process;
  formal_impure : process (all) begin pi.calls_impure(y(2)); end process;
  own_signal : process (all) begin pi.reads; end process;
  index : process (all) begin ins; end process;
end architecture;
