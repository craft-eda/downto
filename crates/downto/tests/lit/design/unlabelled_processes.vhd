-- The declarations of a process without a label are told apart by its position
-- among the processes, blocks and generate statements without one around it
-- (DS-3, DS-5, LRM 11.3, 12.1). A type of a subprogram in it has
-- the subprogram in its path too.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: t = work.top(rtl).<unlabelled 0>.t enumeration (a, b) range a to b
-- CHECK-NEXT: type 2: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: t = work.top(rtl).<unlabelled 1>.t enumeration (a, b) range a to b
-- CHECK-NEXT: type 4: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 5: t = work.top(rtl).g.l.t enumeration (a, b) range a to b
-- CHECK-NEXT: type 6: t = work.top(rtl).g.<unlabelled 0>.t enumeration (a, b) range a to b
-- CHECK-NEXT: type 7: u = work.top(rtl).g.<unlabelled 0>.p.u enumeration (e, f) range e to f
-- CHECK-NEXT: type 8: t = work.top(rtl).g.<unlabelled 1>.t enumeration (a, b) range a to b
-- CHECK-NEXT: type 9: v = work.top(rtl).g.<unlabelled 1>.q[].v enumeration (k, l) range k to l
-- CHECK-NEXT: signal q : type 0, unresolved at
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 4 = 0 at
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: variable x : type 1 at
-- CHECK-NEXT: wait
-- CHECK-NEXT: process in block 0: assignment on nothing at
-- CHECK-NEXT: q <= '1'
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: variable x : type 3 at
-- CHECK-NEXT: wait
-- CHECK-NEXT: process l in block 1: process at
-- CHECK-NEXT: variable x : type 5 at
-- CHECK-NEXT: wait
-- CHECK-NEXT: process in block 1: process at
-- CHECK-NEXT: variable x : type 6 at
-- CHECK-NEXT: constant c of work.top(rtl).g.<unlabelled 0>.p : type 7 = f at
-- CHECK-NEXT: variable y : type 7 = f at
-- CHECK-NEXT: wait
-- CHECK-NEXT: process in block 1: process at
-- CHECK-NEXT: variable x : type 8 at
-- CHECK-NEXT: call subprogram 0()
-- CHECK-NEXT: wait
-- CHECK-NEXT: subprogram 0: procedure work.top(rtl).g.<unlabelled 1>.q[] in process 5 at
-- CHECK-NEXT: variable z : type 9 at
-- FILE: t.vhd
entity top is end entity;
architecture rtl of top is
  signal q : bit;
begin
  process
    type t is (a, b);
    variable x : t;
  begin
    wait;
  end process;
  q <= '1';
  g : for i in 0 to 0 generate
    l : process
      type t is (a, b);
      variable x : t;
    begin
      wait;
    end process;
    process
      type t is (a, b);
      variable x : t;
      package p is
        type u is (e, f);
        constant c : u := f;
      end package;
      variable y : p.u := p.c;
    begin
      wait;
    end process;
    process
      procedure q is
        type v is (k, l);
        variable z : v;
      begin
      end;
      type t is (a, b);
      variable x : t;
    begin
      q;
      wait;
    end process;
  end generate;
  process
    type t is (a, b);
    variable x : t;
  begin
    wait;
  end process;
end architecture;
