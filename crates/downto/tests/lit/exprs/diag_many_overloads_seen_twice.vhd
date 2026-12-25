-- Twenty overloads of a function, each visible directly and through an
-- alias of another package, are one interpretation each, as an alias
-- denotes the declaration itself (LRM 6.6.1, 12.5): the context chooses
-- one of them, and where it cannot, they are counted once.
-- RUN: not downto exprs --unit work.p t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   1934..1935 f : work.q.t1 via work.q.f[1]
-- CHECK-NEXT:   1962..1963 f : work.q.t20 via work.q.f[20]
-- CHECK-NEXT:   1994..2001 f = l13 : std.standard.boolean via implicit "=" [work.q.t13, work.q.t13] of work.q.t13
-- CHECK-NEXT:   1994..1995 f : work.q.t13 via work.q.f[13]
-- CHECK-NEXT:   1998..2001 l13 : work.q.t13 via work.q.l13
-- CHECK-NEXT:   2029..2030 m : work.q.t17 via work.q.m[17]
-- CHECK-NEXT:   2061..2062 f : error
-- CHECK-NEXT:   2092..2097 f = m : error
-- CHECK-NEXT:   2092..2093 f : deferred (context)
-- CHECK-NEXT:   2096..2097 m : deferred (context)
-- CHECK-NEXT: t.vhd:2061..2062: error[DT0302]: expression of type t1, t2, t3 or 17 other types where type boolean is required
-- CHECK-NEXT: t.vhd:20..22: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:42..44: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:64..66: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:2092..2097: error[DT0305]: ambiguous operator "=": 20 interpretations fit: predefined "=" [t1, t1 return boolean]; predefined "=" [t2, t2 return boolean]; predefined "=" [t3, t3 return boolean]; predefined "=" [t4, t4 return boolean] and 16 more
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package q is
  type t1 is (l1, m);
  type t2 is (l2, m);
  type t3 is (l3, m);
  type t4 is (l4, m);
  type t5 is (l5, m);
  type t6 is (l6, m);
  type t7 is (l7, m);
  type t8 is (l8, m);
  type t9 is (l9, m);
  type t10 is (l10, m);
  type t11 is (l11, m);
  type t12 is (l12, m);
  type t13 is (l13, m);
  type t14 is (l14, m);
  type t15 is (l15, m);
  type t16 is (l16, m);
  type t17 is (l17, m);
  type t18 is (l18, m);
  type t19 is (l19, m);
  type t20 is (l20, m);
  function f return t1;
  function f return t2;
  function f return t3;
  function f return t4;
  function f return t5;
  function f return t6;
  function f return t7;
  function f return t8;
  function f return t9;
  function f return t10;
  function f return t11;
  function f return t12;
  function f return t13;
  function f return t14;
  function f return t15;
  function f return t16;
  function f return t17;
  function f return t18;
  function f return t19;
  function f return t20;
end package;
package again is
  alias f is work.q.f [return work.q.t1];
  alias f is work.q.f [return work.q.t2];
  alias f is work.q.f [return work.q.t3];
  alias f is work.q.f [return work.q.t4];
  alias f is work.q.f [return work.q.t5];
  alias f is work.q.f [return work.q.t6];
  alias f is work.q.f [return work.q.t7];
  alias f is work.q.f [return work.q.t8];
  alias f is work.q.f [return work.q.t9];
  alias f is work.q.f [return work.q.t10];
  alias f is work.q.f [return work.q.t11];
  alias f is work.q.f [return work.q.t12];
  alias f is work.q.f [return work.q.t13];
  alias f is work.q.f [return work.q.t14];
  alias f is work.q.f [return work.q.t15];
  alias f is work.q.f [return work.q.t16];
  alias f is work.q.f [return work.q.t17];
  alias f is work.q.f [return work.q.t18];
  alias f is work.q.f [return work.q.t19];
  alias f is work.q.f [return work.q.t20];
end package;
use work.q.all;
use work.again.all;
package p is
  constant first : t1 := f;
  constant last : t20 := f;
  constant same : boolean := f = l13;
  constant value : t17 := m;
  constant none : boolean := f;
  constant any : boolean := f = m;
end package;
