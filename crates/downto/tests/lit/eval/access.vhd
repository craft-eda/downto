-- Calls whose bodies use access types are evaluated. An allocator creates
-- an object and gives an access value that designates it (LRM 9.3.7): a
-- qualified expression gives its initial value, a subtype indication the
-- default value of the designated subtype (`defaults`). `.all` names the
-- designated object, and a selected, indexed or slice name whose prefix is
-- of an access type names it implicitly (8.1, 8.3, 8.4, 8.5); writes through
-- such names reach the object, also through an access parameter of mode in
-- (`through`). Two access values are equal when both are null or both
-- designate the same object (9.2.3). DEALLOCATE returns the object, sets
-- its parameter to null, and has no effect on null (5.4.3); returned
-- objects give their storage back (`fill` creates 64 objects of 2**20
-- elements, one at a time). NVC 1.23.1 and GHDL 6.1.0 give the same
-- values, except that NVC rejects the writes in `poke` through the
-- parameter of mode in, which 6.5.2 does not forbid: the designated object
-- is not part of the parameter.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.acc package t.vhd
-- CHECK-NEXT:   subtype work.acc.small = range 0 to 7
-- CHECK-NEXT: work.acc package body t.vhd
-- CHECK-NEXT:   constant work.acc(body).c_sum = 5050
-- CHECK-NEXT:   constant work.acc(body).c_defaults = 3
-- CHECK-NEXT:   constant work.acc(body).c_through = "XYZ423" (1 to 6)
-- CHECK-NEXT:   constant work.acc(body).c_equality = 111
-- CHECK-NEXT:   constant work.acc(body).c_freed = 1
-- CHECK-NEXT:   constant work.acc(body).c_fill = 64
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package acc is
  type node;
  type node_ptr is access node;
  type node is record
    item : integer;
    rest : node_ptr;
  end record;
  subtype small is integer range 0 to 7;
  type small_ptr is access small;
  type int_ptr is access integer;
  type str_ptr is access string;
  type bv_ptr is access bit_vector;
  function sum_list(n : natural) return integer;
  function defaults return integer;
  function through return string;
  function equality return integer;
  function freed return integer;
  function fill(n : natural) return natural;
  procedure poke(variable p : in str_ptr);
  procedure bump(variable x : inout integer);
end package;
package body acc is
  -- Each node is created by a qualified allocator and returned by
  -- DEALLOCATE; the list is walked through implicit dereferences.
  function sum_list(n : natural) return integer is
    variable head, used : node_ptr;
    variable s : integer := 0;
  begin
    for i in 1 to n loop
      head := new node'(i, head);
    end loop;
    while head /= null loop
      s := s + head.item;
      used := head;
      head := head.rest;
      deallocate(used);
    end loop;
    return s;
  end function;
  -- An allocator with a subtype indication gives the default value of
  -- the designated subtype: SMALL'LEFT, INTEGER'LEFT, and NUL elements.
  function defaults return integer is
    variable a : small_ptr := new small;
    variable b : int_ptr := new integer;
    variable c : str_ptr := new string(1 to 3);
    variable d : node_ptr := new node;
  begin
    if b.all /= integer'left or d.rest /= null or d.item /= integer'left then
      return -1;
    end if;
    return a.all + character'pos(c(2)) + c'length;
  end function;
  procedure poke(variable p : in str_ptr) is
  begin
    p(1) := 'X';
    p.all(3) := 'Z';
  end procedure;
  procedure bump(variable x : inout integer) is
  begin
    x := x + 1;
  end procedure;
  -- Writing through the access value of a parameter of mode in, and an
  -- element of a designated object as an actual of mode inout.
  function through return string is
    variable s : str_ptr := new string'("abc");
    variable i : int_ptr := new integer'(41);
  begin
    poke(s);
    bump(i.all);
    s(2 to 2) := "Y";
    return s.all & integer'image(i.all) & integer'image(s'length);
  end function;
  -- Access values are equal when both are null or both designate the
  -- same object (LRM 9.2.3).
  function equality return integer is
    variable p : int_ptr := new integer'(1);
    variable q : int_ptr := new integer'(1);
    variable r : int_ptr := p;
    variable n : int_ptr;
    variable c : integer := 0;
  begin
    if p = r then c := c + 1; end if;
    if p /= q then c := c + 10; end if;
    if n = null then c := c + 100; end if;
    return c;
  end function;
  -- DEALLOCATE of null has no effect, and sets its parameter to null.
  function freed return integer is
    variable p : int_ptr := new integer'(5);
    variable n : int_ptr;
  begin
    deallocate(n);
    deallocate(p);
    if p = null then
      return 1;
    end if;
    return 0;
  end function;
  -- Objects returned by DEALLOCATE give back their storage: 64 objects of
  -- 2**20 elements fit when each is returned before the next is created.
  function fill(n : natural) return natural is
    variable v : bit_vector(0 to 2**20 - 1);
    variable p : bv_ptr;
    variable c : natural := 0;
  begin
    for i in 1 to n loop
      p := new bit_vector'(v);
      c := c + p'length / 2**20;
      deallocate(p);
    end loop;
    return c;
  end function;
  constant c_sum : integer := sum_list(100);
  constant c_defaults : integer := defaults;
  constant c_through : string := through;
  constant c_equality : integer := equality;
  constant c_freed : integer := freed;
  constant c_fill : natural := fill(64);
end package body;
