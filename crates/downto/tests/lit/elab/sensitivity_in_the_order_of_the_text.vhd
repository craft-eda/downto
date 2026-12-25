-- A sensitivity set lists each signal once, where its first name begins in
-- the text: a name before the names in its index expressions and after its
-- attributes, the selector of a selected assignment before the target, and
-- a delay after the value it belongs to. The set of `all` (LRM 11.3) and that
-- of a concurrent statement (11.6) have the same order; the second leaves the
-- delays out. In the set of `all`, the names in the subprograms the process
-- declares follow those in its statements.
-- RUN: downto elab --top work.e t.vhd | FileCheck %s
-- CHECK:   implicit: assignment
-- CHECK-NEXT:     sensitivity v'delayed, w, i
-- CHECK-NOT: ,
-- CHECK:   static_index: assignment
-- CHECK-NEXT:     sensitivity v(2), w, i
-- CHECK-NOT: ,
-- CHECK:   selected: assignment
-- CHECK-NEXT:     sensitivity i, j, w, k, v
-- CHECK-NOT: ,
-- CHECK:   conditional: assignment
-- CHECK-NEXT:     sensitivity j, w(0), c, v(1)
-- CHECK-NOT: ,
-- CHECK:   implicit_all: process
-- CHECK-NEXT:     sensitivity all: v'delayed, w, i
-- CHECK-NOT: ,
-- CHECK:   static_index_all: process
-- CHECK-NEXT:     sensitivity all: v(2), w
-- CHECK-NOT: ,
-- CHECK:   selected_all: process
-- CHECK-NEXT:     sensitivity all: i, j, w, k, v
-- CHECK-NOT: ,
-- CHECK:   conditional_all: process
-- CHECK-NEXT:     sensitivity all: j, w(0), t, c, v(1)
-- CHECK-NOT: ,
-- CHECK:   nested_all: process
-- CHECK-NEXT:     sensitivity all: c, k, w, i, j, v
-- CHECK-NOT: ,
-- CHECK:   subprogram_all: process
-- CHECK-NEXT:     sensitivity all: c, i, j
-- CHECK-NOT: ,
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  signal v, w : bit_vector(0 to 3);
  signal i, j, k : integer range 0 to 3;
  signal c : boolean;
  signal t : time;
  signal x, y, z : bit_vector(0 to 3);
  signal n, o, p, q : bit_vector(0 to 3);
  signal r : bit;
  signal u : integer;
begin
  implicit : x(0) <= v'delayed(w'length * 1 ns)(i);
  static_index : x(1) <= v(w'length - 2) and w(i mod 1) when w'event else v(2);
  selected : with i select
    y(j) <= w(k mod 1) when 0,
            v(k) when others;
  conditional : z(j) <= w(0) after t when c else v(1);
  implicit_all : process (all) is
  begin
    p(0) <= v'delayed(w'length * 1 ns)(i);
  end process;
  static_index_all : process (all) is
  begin
    r <= v(w'length - 2);
  end process;
  selected_all : process (all) is
  begin
    with i select
      o(j) <= w(k) when 0,
              v(k) when others;
  end process;
  conditional_all : process (all) is
  begin
    n(j) <= w(0) after t when c else v(1);
  end process;
  nested_all : process (all) is
  begin
    if c then
      while k < 2 loop
        q(0) <= w(i);
      end loop;
    else
      q(j) <= v(k);
    end if;
  end process;
  subprogram_all : process (all) is
    procedure g is
    begin
      u <= i + j;
    end procedure;
  begin
    if c then
      g;
    end if;
  end process;
end architecture;
