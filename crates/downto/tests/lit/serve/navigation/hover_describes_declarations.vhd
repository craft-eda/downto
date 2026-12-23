-- Hover names the kind and expanded name of what a name denotes, with its
-- type as `downto types` prints it, and the value `downto eval` gives a
-- constant. An enumeration literal and a predefined operation are named by
-- their declaration.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 {"contents":{"kind":"plaintext","value":"constant work.p.w : std.standard.natural (base std.standard.integer)\nconstant work.p.w = 8"},"range":{"end":{"character":12,"line":5},"start":{"character":11,"line":5}}}
-- CHECK: reply 2 {"contents":{"kind":"plaintext","value":"constant work.p.width : std.standard.natural (base std.standard.integer)\nconstant work.p.width = 8"},"range":{"end":{"character":31,"line":5},"start":{"character":26,"line":5}}}
-- CHECK: reply 3 {"contents":{"kind":"plaintext","value":"literal work.p.green : work.p.color"},"range":{"end":{"character":29,"line":6},"start":{"character":24,"line":6}}}
-- CHECK: reply 4 {"contents":{"kind":"plaintext","value":"implicit \"=\" [std.standard.integer, std.standard.integer return std.standard.boolean]"},"range":{"end":{"character":59,"line":6},"start":{"character":58,"line":6}}}
-- CHECK: reply 5 {"contents":{"kind":"plaintext","value":"signal work.p.s : work.p.word"},"range":{"end":{"character":10,"line":4},"start":{"character":9,"line":4}}}
-- CHECK: reply 6 {"contents":{"kind":"plaintext","value":"constant work.p.n : std.standard.boolean\nconstant work.p.n = true"},"range":{"end":{"character":42,"line":6},"start":{"character":41,"line":6}}}
-- FILE: session
initialize
open a.vhd
request 1 textDocument/hover {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":5,"character":11}}
request 2 textDocument/hover {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":5,"character":26}}
request 3 textDocument/hover {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":6,"character":24}}
request 4 textDocument/hover {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":6,"character":58}}
request 5 textDocument/hover {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":4,"character":9}}
request 6 textDocument/hover {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":6,"character":41}}
-- FILE: a.vhd
package p is
  type color is (red, green, blue);
  constant width : natural := 4 * 2;
  type word is array (width - 1 downto 0) of bit;
  signal s : word;
  constant w : natural := width;
  constant c : color := green;  constant n : boolean := w = 8;
end package;
