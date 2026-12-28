-- The range of a loop can be that of what an access value designates, of an element or
-- record element that is an access value, and of the result of a call (LRM 8.1, 10.10,
-- 16.2.3). Its parameter has the type of that index, which it has in the loop too.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: for k : type 11 in p.all'range(1) loop at
-- CHECK-NEXT: s := k
-- CHECK: for k : type 11 in p.all'range(1) loop at
-- CHECK-NEXT: s := k
-- CHECK: for k : type 11 in p.all'reverse_range(1) loop at
-- CHECK-NEXT: s := k
-- CHECK: for k : type 11 in r.all.v.all'range(1) loop at
-- CHECK-NEXT: s := k
-- CHECK: for k : type 11 in x.all(0).all'range(1) loop at
-- CHECK-NEXT: s := k
-- CHECK: for k : type 11 in r.all.v.all'low to r.all.v.all'high loop at
-- CHECK-NEXT: s := k
-- CHECK: for k : type 11 in p.all'low to p.all'high loop at
-- CHECK-NEXT: s := k
-- CHECK: for k : type 11 in subprogram 0(n)'range(1) loop at
-- CHECK-NEXT: s := k
-- CHECK: for k : type 11 in subprogram 0(n)'low to subprogram 0(n)'high loop at
-- CHECK-NEXT: s := k
-- CHECK: for k : type 12 in g.all'range(2) loop at
-- CHECK-NEXT: b := k
-- CHECK-NOT: error
-- CHECK-NOT: DT0600
-- FILE: t.vhd
entity top is
end entity;
architecture sim of top is
  type vec is array (natural range <>) of integer;
  type vec_ptr is access vec;
  type rec is record v : vec_ptr; end record;
  type rec_ptr is access rec;
  type ptrs is array (natural range <>) of vec_ptr;
  type ptrs_ptr is access ptrs;
  type grid is array (natural range <>, bit range <>) of bit;
  type grid_ptr is access grid;
  function f(n : natural) return vec is
    variable r : vec(1 to n);
  begin
    return r;
  end function;
begin
  process
    variable p : vec_ptr;
    variable r : rec_ptr;
    variable x : ptrs_ptr;
    variable g : grid_ptr;
    variable n : natural;
    variable s : integer;
    variable b : bit;
  begin
    for k in p'range loop s := k; end loop;
    for k in p.all'range loop s := k; end loop;
    for k in p.all'reverse_range loop s := k; end loop;
    for k in r.v.all'range loop s := k; end loop;
    for k in x(0)'range loop s := k; end loop;
    for k in r.v.all'low to r.v'high loop s := k; end loop;
    for k in p'low to p'high loop s := k; end loop;
    for k in f(n)'range loop s := k; end loop;
    for k in f(n)'low to f(n)'high loop s := k; end loop;
    for k in g.all'range(2) loop b := k; end loop;
    wait;
  end process;
end architecture;
