-- A process with `all` cannot be a parent of a subprogram that another design
-- unit declares and that reads an explicitly declared signal, or an implicit
-- signal of one, other than its formal signal parameters and those of its
-- parents (LRM 11.3, DT0420). The entity of the architecture is another unit
-- too. A signal is read by evaluation, also in a declaration, as the actual of
-- a formal of mode in or inout, and by an attribute that gives its history
-- (6.5.2). Each such subprogram is reported once, at the call that leads to it
-- first. The processes `ok_*` have no error: they call subprograms that read
-- parameters only, take attributes that read no signal, read an implicit
-- signal of a parameter or drive a signal parameter, or are of the unit that
-- declares the subprogram, or have a list.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0420]: function plain of package work.lib reads the signal s, so a process of another design unit with the sensitivity list all cannot call it (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function hidden of package body work.lib reads the signal t, so a process of another design unit with the sensitivity list all cannot call it through function deep (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: procedure passes of package work.lib reads the signal s,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function event of package work.lib reads the signal d,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function in_declaration of package work.lib reads the signal s,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: procedure index of package work.lib reads the signal i,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function outside of package work.lib reads the signal x,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function method of package work.lib reads the signal s,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function "and" of package work.lib reads the signal s,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function header of entity work.e reads the signal p,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function aliased of package work.lib reads the signal s,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function plain of package work.lib reads the signal s, so a process of another design unit with the sensitivity list all cannot call it through function own_calls (LRM 11.3)
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NEXT: error[DT0420]: function in_index of package work.lib reads the signal i,
-- CHECK-NEXT: note: the signal is read here
-- CHECK-NOT: error
-- FILE: t.vhd
package lib is
  signal s, t : bit;
  alias d : bit is s'delayed;
  signal v : bit_vector(0 to 3);
  signal i : integer range 0 to 3;
  impure function plain return bit;
  impure function deep return bit;
  procedure passes (signal x : in bit; variable o : out bit);
  procedure given (signal x : in bit; variable o : out bit);
  procedure drives (signal x : out bit_vector);
  procedure index (signal x : out bit_vector);
  impure function attributes return integer;
  impure function event return boolean;
  impure function in_declaration return bit;
  impure function outside return bit;
  impure function aliased return bit;
  impure function in_index return integer;
  impure function nothing return bit;
  type prot is protected
    impure function method return bit;
  end protected;
  impure function "and" (l : bit; r : integer) return bit;
end package;
package body lib is
  impure function plain return bit is begin return s; end function;
  impure function hidden return bit is begin return t; end function;
  impure function deep return bit is begin return hidden; end function;
  procedure given (signal x : in bit; variable o : out bit) is
    alias ax : bit is x;
    procedure inner is begin o := x or ax; end procedure;
  begin
    o := x;
    if x'event then inner; end if;
  end procedure;
  procedure passes (signal x : in bit; variable o : out bit) is
  begin
    given(s, o);
  end procedure;
  procedure drives (signal x : out bit_vector) is begin x(0) <= '1'; end procedure;
  procedure index (signal x : out bit_vector) is begin x(i) <= '1'; end procedure;
  impure function attributes return integer is
    alias a : bit_vector(3 downto 0) is v;
  begin
    return v'length + a'left;
  end function;
  impure function event return boolean is
  begin
    return d'event;
  end function;
  impure function in_declaration return bit is
    constant c : bit := s;
  begin
    return c;
  end function;
  impure function outside return bit is
  begin
    return << signal .e.x : bit >>;
  end function;
  impure function aliased return bit is begin return s; end function;
  impure function in_index return integer is
    constant c : string(1 to 4) := "abcd";
  begin
    return character'pos(c(i + 1));
  end function;
  impure function nothing return bit is begin return '1'; end function;
  type prot is protected body
    impure function method return bit is begin return s; end function;
  end protected body;
  impure function "and" (l : bit; r : integer) return bit is
  begin
    return s;
  end function;
end package body;
use work.lib.all;
entity e is
  port (p : in bit);
  impure function header return bit is begin return p; end function;
begin
  ok_header : process (all) begin assert header = '0'; end process;
end entity;
architecture a of e is
  signal x : bit;
  signal y : bit_vector(0 to 3);
  shared variable sv : prot;
  alias al is aliased [return bit];
  impure function own return bit is begin return x or s; end function;
  impure function own_calls return bit is begin return x or plain; end function;
begin
  c1 : process (all) variable k : bit; begin k := plain; k := plain; end process;
  c2 : process (all) variable k : bit; begin k := deep; end process;
  c3 : process (all) variable k : bit; begin passes(x, k); end process;
  c4 : process (all) begin assert event; end process;
  c5 : process (all) variable k : bit; begin k := in_declaration; end process;
  c6 : process (all) begin index(y); end process;
  c7 : process (all) variable k : bit := outside; begin end process;
  c8 : process (all) variable k : bit; begin k := sv.method; end process;
  c9 : process (all) variable k : bit; begin k := '1' and 1; end process;
  c10 : process (all) variable k : bit; begin k := header; end process;
  c11 : process (all) variable k : bit; begin k := al; end process;
  c12 : process (all) variable k : bit; begin k := own_calls; end process;
  c13 : process (all) begin assert in_index = 0; end process;
  ok_given : process (all) variable k : bit; begin given(x, k); given(s, k); end process;
  ok_drives : process (all) begin drives(y); end process;
  ok_attributes : process (all) begin assert attributes = 7; end process;
  ok_nothing : process (all) variable k : bit; begin k := nothing; end process;
  ok_own : process (all) variable k : bit; begin k := own; end process;
  ok_nested : process (all)
    impure function f return bit is begin return x or s; end function;
    variable k : bit;
  begin
    k := f;
  end process;
  ok_list : process (x) variable k : bit; begin k := plain; end process;
  ok_waits : process variable k : bit; begin k := plain; wait; end process;
end architecture;
