-- A process with `all` is a parent of every subprogram it calls (LRM 4.3),
-- whatever the call looks like: a function without arguments whose result is
-- indexed, selected from or dereferenced, the condition operator of a
-- condition that is not of type BOOLEAN (9.2.9), and a call in an index of a
-- target, in a choice, in an allocator or in a declaration.
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK:   indexed: process
-- CHECK-NEXT:     sensitivity all: v
-- CHECK-NOT: ,
-- CHECK:   indexed_with_default: process
-- CHECK-NEXT:     sensitivity all: v
-- CHECK-NOT: ,
-- CHECK:   expanded: process
-- CHECK-NEXT:     sensitivity all: v
-- CHECK-NOT: ,
-- CHECK:   indexed_twice: process
-- CHECK-NEXT:     sensitivity all: v(0 to 3), v(4 to 7)
-- CHECK-NOT: ,
-- CHECK:   selected: process
-- CHECK-NEXT:     sensitivity all: s
-- CHECK-NOT: ,
-- CHECK:   selected_and_indexed: process
-- CHECK-NEXT:     sensitivity all: s
-- CHECK-NOT: ,
-- CHECK:   dereferenced: process
-- CHECK-NEXT:     sensitivity all: v(3)
-- CHECK-NOT: ,
-- CHECK:   dereferenced_by_index: process
-- CHECK-NEXT:     sensitivity all: v(3)
-- CHECK-NOT: ,
-- CHECK:   prefix_of_attribute: process
-- CHECK-NEXT:     sensitivity all: v(0 to 3), v(4 to 7)
-- CHECK-NOT: ,
-- CHECK:   method: process
-- CHECK-NEXT:     sensitivity all: v
-- CHECK-NOT: ,
-- CHECK:   target_index: process
-- CHECK-NEXT:     sensitivity all: n
-- CHECK-NOT: ,
-- CHECK:   target_dereferenced: process
-- CHECK-NEXT:     sensitivity all: v(3)
-- CHECK-NOT: ,
-- CHECK:   aggregate_choice: process
-- CHECK-NEXT:     sensitivity all: n
-- CHECK-NOT: ,
-- CHECK:   allocator_bound: process
-- CHECK-NEXT:     sensitivity all: n
-- CHECK-NOT: ,
-- CHECK:   allocator_value: process
-- CHECK-NEXT:     sensitivity all: v
-- CHECK-NOT: ,
-- CHECK:   declared_bound: process
-- CHECK-NEXT:     sensitivity all: n
-- CHECK-NOT: ,
-- CHECK:   declared_type: process
-- CHECK-NEXT:     sensitivity all: n
-- CHECK-NOT: ,
-- CHECK:   declared_in_package: process
-- CHECK-NEXT:     sensitivity all: n
-- CHECK-NOT: ,
-- CHECK:   if_condition: process
-- CHECK-NEXT:     sensitivity all: r, t
-- CHECK-NOT: ,
-- CHECK:   while_condition: process
-- CHECK-NEXT:     sensitivity all: r, t
-- CHECK-NOT: ,
-- CHECK:   exit_condition: process
-- CHECK-NEXT:     sensitivity all: r, t
-- CHECK-NOT: ,
-- CHECK:   next_condition: process
-- CHECK-NEXT:     sensitivity all: r, t
-- CHECK-NOT: ,
-- CHECK:   assertion: process
-- CHECK-NEXT:     sensitivity all: r, t
-- CHECK-NOT: ,
-- CHECK:   conditional_signal: process
-- CHECK-NEXT:     sensitivity all: r, t
-- CHECK-NOT: ,
-- CHECK:   conditional_variable: process
-- CHECK-NEXT:     sensitivity all: r, t
-- CHECK-NOT: ,
-- CHECK:   condition_in_called: process
-- CHECK-NEXT:     sensitivity all: r, t
-- CHECK-NOT: ,
-- CHECK:   names_only: process
-- CHECK-NEXT:     sensitivity all: v(0)
-- CHECK-NOT: ,
-- CHECK-NOT: sensitivity
-- FILE: t.vhd
entity e is
  port (y : out bit_vector(0 to 7); z : out bit_vector(0 to 7));
end entity;
architecture x of e is
  type rec is record f : bit; end record;
  type wide is record w : bit_vector(0 to 1); end record;
  type nested is array (0 to 1) of bit_vector(0 to 3);
  type ptr is access bit_vector;
  signal v : bit_vector(0 to 7);
  signal n : natural;
  signal t : bit;
  signal r : rec;
  signal s : wide;
  impure function fa return bit_vector is begin return v; end function;
  impure function fd (k : integer := 1) return bit_vector is begin return v; end function;
  impure function fw return wide is begin return s; end function;
  impure function fv return nested is begin return (v(0 to 3), v(4 to 7)); end function;
  impure function fn return natural is begin return n; end function;
  impure function mk return ptr is begin
    assert v(3) = '1';
    return new bit_vector'("00000000");
  end function;
  impure function "??" (x : rec) return boolean is begin return t = '1'; end function;
  type prot is protected
    impure function av return bit_vector;
  end protected;
  type prot is protected body
    impure function av return bit_vector is begin return v; end function;
  end protected body;
  shared variable sv : prot;
  procedure on_condition is
  begin
    if r then null; end if;
  end procedure;
  attribute kind : integer;
  attribute kind of fa [return bit_vector] : function is 1;
  alias other is fa [return bit_vector];
begin
  indexed : process (all) variable k : bit; begin k := fa(1); end process;
  indexed_with_default : process (all) variable k : bit; begin k := fd(1); end process;
  expanded : process (all) variable k : bit; begin k := x.fa(2); end process;
  indexed_twice : process (all) variable k : bit; begin k := fv(1)(2); end process;
  selected : process (all) variable k : bit_vector(0 to 1); begin k := fw.w; end process;
  selected_and_indexed : process (all) variable k : bit; begin k := fw.w(0); end process;
  dereferenced : process (all) variable k : bit_vector(0 to 7); begin k := mk.all; end process;
  dereferenced_by_index : process (all) variable k : bit; begin k := mk(1); end process;
  prefix_of_attribute : process (all) variable k : natural; begin k := fv(1)'length; end process;
  method : process (all) variable k : bit; begin k := sv.av(1); end process;
  target_index : process (all) begin y(fn) <= '1'; end process;
  target_dereferenced : process (all) begin mk(1) := '1'; mk.all(2) := '1'; end process;
  aggregate_choice : process (all) variable k : bit_vector(0 to 7); begin
    k := (fn => '1');
  end process;
  allocator_bound : process (all) variable k : ptr; begin k := new bit_vector(0 to fn); end process;
  allocator_value : process (all) variable k : ptr; begin k := new bit_vector'(fa); end process;
  declared_bound : process (all) variable k : bit_vector(0 to fn); begin null; end process;
  declared_type : process (all) type a is array (0 to fn) of bit; begin null; end process;
  declared_in_package : process (all)
    package p is constant c : natural := fn; end package;
  begin null; end process;
  if_condition : process (all) begin if r then null; end if; end process;
  while_condition : process (all) begin while r loop null; end loop; end process;
  exit_condition : process (all) begin loop exit when r; end loop; end process;
  next_condition : process (all) begin for i in 0 to 1 loop next when r; end loop; end process;
  assertion : process (all) begin assert r; end process;
  conditional_signal : process (all) begin z(0) <= '1' when r else '0'; end process;
  conditional_variable : process (all) variable k : bit; begin k := '1' when r else '0'; end process;
  condition_in_called : process (all) begin on_condition; end process;
  -- Only names of the function, and no call.
  names_only : process (all)
    alias also is fa [return bit_vector];
    constant c : integer := fa [return bit_vector]'kind;
    constant p : string := fa [return bit_vector]'path_name;
    variable k : bit;
  begin k := v(0); end process;
end architecture;
