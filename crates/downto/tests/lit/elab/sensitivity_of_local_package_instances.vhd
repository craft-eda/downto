-- A package instance that a process or a called subprogram declares is a
-- package with the declarations of its uninstantiated package and of the body
-- of that (LRM 4.9), so the calls in these are of the process or subprogram,
-- and the set of `all` has the signals the functions read (LRM 4.3, 11.3): in
-- initial values, subtypes, the defaults of generics, attribute
-- specifications and protected type bodies, and in the packages and instances
-- it declares. A subprogram of the package counts where it is called. So does
-- the generic list of a generic subprogram (4.4). A generic subprogram that is
-- not known gives an unknown. The process does not contain the calls in a
-- protected type body that it does not declare, so an object of the type adds
-- nothing. A function of another design unit that reads a signal is an error.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: inst: process
-- CHECK-NEXT: sensitivity all: n, m
-- CHECK-NOT: ,
-- CHECK: incalled: process
-- CHECK-NEXT: sensitivity all: n, m
-- CHECK-NOT: ,
-- CHECK: body_called: process
-- CHECK-NEXT: sensitivity all: n, m, o
-- CHECK-NOT: ,
-- CHECK: in_default_of_generic: process
-- CHECK-NEXT: sensitivity all: q, m, o, n
-- CHECK-NOT: ,
-- CHECK: nested: process
-- CHECK-NEXT: sensitivity all: q, n, m
-- CHECK-NOT: ,
-- CHECK: in_plain: process
-- CHECK-NEXT: sensitivity all: n, m, q
-- CHECK-NOT: ,
-- CHECK: of_library: process
-- CHECK-NEXT: sensitivity all: ps
-- CHECK-NOT: ,
-- CHECK: of_nested: process
-- CHECK-NEXT: sensitivity all: ps
-- CHECK-NOT: ,
-- CHECK: not_known: process
-- CHECK-NEXT: sensitivity all: ?
-- CHECK-NOT: ,
-- CHECK: subprogram: process
-- CHECK-NEXT: sensitivity all: n
-- CHECK-NOT: ,
-- CHECK: local_subprogram: process
-- CHECK-NEXT: sensitivity all: n
-- CHECK-NOT: ,
-- CHECK: local_actual: process
-- CHECK-NEXT: sensitivity all: m
-- CHECK-NOT: ,
-- CHECK: local_types: process
-- CHECK-NEXT: sensitivity all: n, m
-- CHECK-NOT: ,
-- CHECK: object: process
-- CHECK-NEXT: sensitivity all:
-- CHECK-NEXT: variable v : pt
-- CHECK: warning[DT0902]
-- CHECK-NOT: error
-- CHECK: error[DT0420]: function rd of package work.lib reads the signal ps, so a process of another design unit with the sensitivity list all cannot call it through package li (LRM 11.3)
-- CHECK: error[DT0420]: function rd of package work.lib reads the signal ps, so a process of another design unit with the sensitivity list all cannot call it through package li (LRM 11.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package lib is
  signal ps : natural;
  impure function rd return natural;
end package;
package body lib is
  impure function rd return natural is
  begin
    return ps;
  end function;
end package body;
package holder is
  package held is
    generic (k : integer);
    constant c : natural := work.lib.rd;
  end package;
end package;
package generic_lib is
  generic (impure function given return natural; pure function plain return natural);
  constant c : natural := work.lib.rd + plain;
end package;
package open_lib is
  generic (impure function given return natural);
  constant c : natural := given;
end package;
entity top is
end entity;
architecture x of top is
  signal n, m, o, q : natural;
  impure function fn return natural is begin return n; end function;
  impure function fm return natural is begin return m; end function;
  impure function fo return natural is begin return o; end function;
  impure function fq return natural is begin return q; end function;
  function zero return natural is begin return 0; end function;
  package gp is
    generic (k : integer);
    constant c : integer := fn;
    procedure p;
  end package;
  package body gp is
    constant d : integer := fm;
    procedure p is
      variable v : natural := fo;
    begin
    end procedure;
  end package body;
  package in_default is
    generic (k : integer := fq);
    type prot is protected
      procedure p;
    end protected;
    attribute a : natural;
    type t is (red, blue);
    subtype s is integer range 0 to fm;
    attribute a of t : type is fo;
  end package;
  package body in_default is
    type prot is protected body
      variable v : natural := fn;
      procedure p is begin end procedure;
    end protected body;
  end package body;
  package outer is
    generic (j : integer);
    package plain is
      package inner is new gp generic map (j);
      constant own : integer := fq;
    end package;
  end package;
  procedure called is
    package li is new gp generic map (1);
  begin
  end procedure;
  procedure calls_it is
    package li is new gp generic map (1);
  begin
    li.p;
  end procedure;
  impure function gf generic (k : natural := fn) parameter (x : natural) return natural is
  begin
    return k;
  end function;
  function made is new gf generic map (1);
  type pt is protected
    procedure go;
  end protected;
  type pt is protected body
    variable v : natural := fn;
    procedure go is
    begin
    end procedure;
  end protected body;
begin
  inst : process (all)
    package li is new gp generic map (k => 1);
  begin
  end process;
  incalled : process (all)
  begin
    called;
  end process;
  body_called : process (all)
  begin
    calls_it;
  end process;
  in_default_of_generic : process (all)
    package li is new in_default generic map (1);
  begin
  end process;
  nested : process (all)
    package li is new outer generic map (1);
  begin
  end process;
  in_plain : process (all)
    package pl is
      package li is new gp generic map (fq);
    end package;
  begin
  end process;
  of_library : process (all)
    package li is new work.generic_lib generic map (fn, zero);
  begin
  end process;
  of_nested : process (all)
    package li is new work.holder.held generic map (1);
  begin
  end process;
  not_known : process (all)
    package li is new work.open_lib generic map (fn);
  begin
  end process;
  subprogram : process (all)
    variable v : natural;
  begin
    v := made(1);
  end process;
  local_subprogram : process (all)
    function li is new gf generic map (1);
    variable v : natural;
  begin
    v := li(1);
  end process;
  local_actual : process (all)
    function li is new gf generic map (fm);
  begin
  end process;
  local_types : process (all)
    type t is array (0 to fn) of bit;
    subtype s is integer range 0 to fm;
  begin
  end process;
  object : process (all)
    variable v : pt;
  begin
  end process;
end architecture;
