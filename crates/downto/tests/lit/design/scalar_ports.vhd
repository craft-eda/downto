-- Generics have their subtype and value, from the request or the default,
-- and ports their mode and subtype with the range evaluated (DS-3, DS-4,
-- LRM 5.2, 6.5.6.2, 6.5.6.3). A subtype that two declarations share is one
-- entry; a constraint written in place has no mark.
-- RUN: downto design --top work.top -g depth=12 t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK:   type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT:   type 1: time = std.standard.time physical (fs = 1, ps = 1000,
-- CHECK-SAME: hr = 3600000000000000000) range
-- CHECK-NEXT:   type 2: real = std.standard.real range
-- CHECK-NEXT:   type 3: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT:   type 4: state_t = work.kinds.state_t enumeration (idle, run, done) range idle to done
-- CHECK-NEXT:   type 5: std.standard.integer range 0 to 11
-- CHECK-NEXT:   type 6: std.standard.integer range 7 downto -8
-- CHECK-NEXT:   type 7: active_t = work.kinds.state_t enumeration (idle, run, done) range run to done
-- CHECK-NEXT:   generic depth : type 0 = 12 at
-- CHECK-NEXT:   generic period : type 1 = 10000000 fs at
-- CHECK-NEXT:   generic ratio : type 2 = 1.5 at
-- CHECK-NEXT:   generic fast : type 3 = true at
-- CHECK-NEXT:   generic first : type 4 = run at
-- CHECK-NEXT:   port index : in type 5, unresolved at
-- CHECK-NEXT:   port level : inout type 6, unresolved at
-- CHECK-NEXT:   port state : buffer type 7, unresolved at
-- CHECK-NEXT:   port ready : out type 3, unresolved = false at
-- CHECK-NEXT:   not yet emitted: subprograms (DS-10)
-- FILE: t.vhd
package kinds is
  type state_t is (idle, run, done);
  subtype active_t is state_t range run to done;
end package;
use work.kinds.all;
entity top is
  generic (
    depth  : positive := 4;
    period : time := 10 ns;
    ratio  : real := 1.5;
    fast   : boolean := true;
    first  : state_t := run);
  port (
    index : in integer range 0 to depth - 1;
    level : inout integer range 7 downto -8;
    state : buffer active_t;
    ready : out boolean := false);
end entity;
architecture rtl of top is
begin
end architecture;
