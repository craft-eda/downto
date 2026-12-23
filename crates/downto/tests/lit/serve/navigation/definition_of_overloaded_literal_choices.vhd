-- An enumeration literal overloaded with another type's literal and used
-- as a choice of a named array aggregate is an occurrence of the literal
-- typing chose for the index type.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 {"range":{"end":{"character":27,"line":1},"start":{"character":24,"line":1}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 2 {"range":{"end":{"character":22,"line":1},"start":{"character":18,"line":1}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 3 [{"range":{"end":{"character":47,"line":4},"start":{"character":44,"line":4}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":28,"line":5},"start":{"character":25,"line":5}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 4 {"range":{"end":{"character":32,"line":1},"start":{"character":29,"line":1}},"uri":"file:///work/a.vhd"}
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":4,"character":44}}
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":4,"character":31}}
request 3 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":1,"character":24},"context":{"includeDeclaration":false}}
request 4 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":6,"character":27}}
-- FILE: a.vhd
package p is
  type kind_t is (data, zap, ack);
  type other_t is (zap, data);
  type codes_t is array (kind_t) of bit;
  constant CODES : codes_t := (data => '0', zap => '1', ack => '0');
  constant K : kind_t := zap;
  constant A : codes_t := (ack => '1', others => '0');
end package;
