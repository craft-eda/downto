-- Inside the package declaration of a deferred constant, and inside the
-- package body before the end of its full declaration, a name of the
-- constant may appear only in a default of a component generic or port or
-- of a subprogram parameter (LRM 4.8). Every other name of it there is
-- reported as DT0222, as in an initial value, a subtype bound, a signal
-- value, an alias, an attribute value, an expanded name, a local variable
-- of a subprogram body, the statements of a subprogram or protected method
-- body, and the same in a package nested in an architecture. GHDL 6.1.0
-- rejects each place of work.p; NVC 1.23.1 accepts the bodies of
-- subprograms and methods.
-- RUN: not downto bind p.vhd e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:116..117: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: e.vhd:184..185: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:63..64: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:104..105: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:133..134: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:150..151: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:213..214: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:375..376: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:437..438: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:463..464: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:566..567: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  constant b : integer;
  constant c : integer := b + 1;
  subtype s is integer range 0 to b;
  signal sig : integer := b;
  alias ab is b;
  attribute at : integer;
  attribute at of c : constant is b;
  function f return integer;
  type pt is protected
    function m return integer;
  end protected;
end package;
package body p is
  constant d : integer := p.b;
  function f return integer is
    variable v : integer := b;
  begin
    return v + b;
  end function;
  type pt is protected body
    function m return integer is
    begin
      return b;
    end function;
  end protected body;
  constant b : integer := 4;
end package body;
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  package n is
    constant b : integer;
    constant c : integer := b;
  end package n;
  package body n is
    constant d : integer := b;
    constant b : integer := 1;
  end package body n;
begin
end architecture;
