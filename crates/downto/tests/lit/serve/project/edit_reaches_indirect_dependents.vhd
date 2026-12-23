-- An edit reaches the files that depend on the edited one through others:
-- c.vhd uses b.vhd, which uses a.vhd. Making the constant of a.vhd
-- negative makes the constant of c.vhd violate its subtype, and the
-- server publishes c.vhd although it was not edited and does not name
-- a.vhd.
-- RUN: downto serve session a.vhd b.vhd c.vhd | FileCheck %s
-- CHECK: reply "init"
-- CHECK-NEXT: publish a.vhd v1 none
-- CHECK-NEXT: reply 1 null
-- CHECK-NEXT: publish a.vhd v2 none
-- CHECK-NEXT: publish c.vhd
-- CHECK-NEXT: error
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":0,"character":0}}
edit a.vhd 0:38 0:39 "-1"
-- FILE: a.vhd
package pa is constant c : integer := 1; end;
-- FILE: b.vhd
use work.pa.all; package pb is constant d : integer := c; end;
-- FILE: c.vhd
use work.pb.all; entity e is constant x : natural := d; end;
