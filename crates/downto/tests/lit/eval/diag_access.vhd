-- A name that designates through a null access value is an error (LRM 8.1,
-- DT0450): `.all`, a selected name, an indexed name and a target of an
-- assignment. An access value that designates an object DEALLOCATE has
-- returned designates storage that the text gives no value, without making
-- its use an error (5.4.3): the constant is deferred (`dangling`) with no
-- diagnostic, also when the object was returned through another access
-- value. Objects created by allocators in one evaluation may hold 2**24
-- scalar elements; an allocator beyond that stops the evaluation with a
-- warning (DT0408) and defers the constant (`limit`). The ok_ constants
-- are the clean twins. NVC 1.23.1 and GHDL 6.1.0 give the values of the
-- ok_ constants and stop with an error for each null case. On `bad_gone`
-- and `bad_gone_alias` NVC reports nothing and GHDL stops with an internal
-- error.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.c package t.vhd
-- CHECK-NEXT:   type work.c.list = array (1 to 32)
-- CHECK-NEXT: work.c package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.ok_null_all = 7
-- CHECK-NEXT:   constant work.u.bad_null_all : error
-- CHECK-NEXT:   constant work.u.ok_null_field = 8
-- CHECK-NEXT:   constant work.u.bad_null_field : error
-- CHECK-NEXT:   constant work.u.ok_null_index = 'y'
-- CHECK-NEXT:   constant work.u.bad_null_index : error
-- CHECK-NEXT:   constant work.u.ok_null_write = 9
-- CHECK-NEXT:   constant work.u.bad_null_write : error
-- CHECK-NEXT:   constant work.u.ok_gone = 10
-- CHECK-NEXT:   constant work.u.bad_gone : deferred (dangling)
-- CHECK-NEXT:   constant work.u.ok_gone_alias = 11
-- CHECK-NEXT:   constant work.u.bad_gone_alias : deferred (dangling)
-- CHECK-NEXT:   constant work.u.ok_hoard = 16
-- CHECK-NEXT:   constant work.u.bad_hoard : deferred (limit)
-- CHECK-NEXT: t.vhd:2163..2178: error[DT0450]: the access value is null, so it designates no object, in the call of null_all
-- CHECK-NEXT: t.vhd:787..788: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2275..2292: error[DT0450]: the access value is null, so it designates no object, in the call of null_field
-- CHECK-NEXT: t.vhd:961..962: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2393..2410: error[DT0450]: the access value is null, so it designates no object, in the call of null_index
-- CHECK-NEXT: t.vhd:1136..1137: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2507..2524: error[DT0450]: the access value is null, so it designates no object, in the call of null_write
-- CHECK-NEXT: t.vhd:1297..1298: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2808..2817: warning[DT0408]: evaluation stopped: allocated objects, protected and file objects and effects would hold more than 16777216 scalar elements, in the call of hoard
-- CHECK-NEXT: t.vhd:1963..1981: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package c is
  type int_ptr is access integer;
  type rec is record
    a : integer;
  end record;
  type rec_ptr is access rec;
  type str_ptr is access string;
  type bv_ptr is access bit_vector;
  type list is array (1 to 32) of bv_ptr;
  function null_all(alloc : boolean) return integer;
  function null_field(alloc : boolean) return integer;
  function null_index(alloc : boolean) return character;
  function null_write(alloc : boolean) return integer;
  function gone(free : boolean) return integer;
  function gone_alias(free : boolean) return integer;
  function hoard(n : natural) return natural;
end package;
package body c is
  function null_all(alloc : boolean) return integer is
    variable p : int_ptr;
  begin
    if alloc then p := new integer'(7); end if;
    return p.all;
  end function;
  function null_field(alloc : boolean) return integer is
    variable p : rec_ptr;
  begin
    if alloc then p := new rec'(a => 8); end if;
    return p.a;
  end function;
  function null_index(alloc : boolean) return character is
    variable p : str_ptr;
  begin
    if alloc then p := new string'("xy"); end if;
    return p(2);
  end function;
  function null_write(alloc : boolean) return integer is
    variable p : int_ptr;
  begin
    if alloc then p := new integer; end if;
    p.all := 9;
    return p.all;
  end function;
  function gone(free : boolean) return integer is
    variable p : int_ptr := new integer'(10);
    variable q : int_ptr := p;
  begin
    if free then deallocate(p); end if;
    return q.all;
  end function;
  function gone_alias(free : boolean) return integer is
    variable p : rec_ptr := new rec'(a => 11);
    variable q : rec_ptr := p;
  begin
    if free then deallocate(q); end if;
    q := new rec'(a => 12);
    return p.a;
  end function;
  function hoard(n : natural) return natural is
    variable keep : list;
    variable v : bit_vector(0 to 2**20 - 1);
  begin
    for i in 1 to n loop
      keep(i) := new bit_vector'(v);
    end loop;
    return n;
  end function;
end package body;
use work.c.all;
package u is
  constant ok_null_all : integer := null_all(true);
  constant bad_null_all : integer := null_all(false);
  constant ok_null_field : integer := null_field(true);
  constant bad_null_field : integer := null_field(false);
  constant ok_null_index : character := null_index(true);
  constant bad_null_index : character := null_index(false);
  constant ok_null_write : integer := null_write(true);
  constant bad_null_write : integer := null_write(false);
  constant ok_gone : integer := gone(false);
  constant bad_gone : integer := gone(true);
  constant ok_gone_alias : integer := gone_alias(false);
  constant bad_gone_alias : integer := gone_alias(true);
  constant ok_hoard : natural := hoard(16);
  constant bad_hoard : natural := hoard(17);
end package;
