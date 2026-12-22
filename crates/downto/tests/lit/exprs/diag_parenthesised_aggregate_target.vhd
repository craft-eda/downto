-- A target is a name or an aggregate (LRM 10.5.2.1, 10.6.2.1), and an
-- aggregate enclosed in parentheses, at any depth, is neither: as the
-- target of a variable, sequential or concurrent signal assignment it is
-- DT0335, and as the actual of a variable or signal parameter DT0341 (LRM
-- 4.2.2.1).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.tg entity t.vhd
-- CHECK-NEXT: work.tg(a) architecture t.vhd
-- CHECK-NEXT:   109..115 0 to 1 : std.standard.integer range
-- CHECK-NEXT:   109..110 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   114..115 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   127..128 v : std.standard.bit_vector
-- CHECK-NEXT:   132..136 "10" : std.standard.bit_vector
-- CHECK-NEXT:   185..191 0 to 1 : std.standard.integer range
-- CHECK-NEXT:   185..186 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   190..191 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   203..204 v : std.standard.bit_vector
-- CHECK-NEXT:   208..212 "10" : std.standard.bit_vector
-- CHECK-NEXT:   274..284 ((v1, v2)) : deferred (context)
-- CHECK-NEXT:   275..283 (v1, v2) : deferred (context)
-- CHECK-NEXT:   276..278 v1 : deferred (context)
-- CHECK-NEXT:   280..282 v2 : deferred (context)
-- CHECK-NEXT:   288..305 bit_vector'("10") : deferred (context)
-- CHECK-NEXT:   299..305 ("10") : deferred (context)
-- CHECK-NEXT:   300..304 "10" : deferred (context)
-- CHECK-NEXT:   311..323 (((s1, s2))) : deferred (context)
-- CHECK-NEXT:   312..322 ((s1, s2)) : deferred (context)
-- CHECK-NEXT:   313..321 (s1, s2) : deferred (context)
-- CHECK-NEXT:   314..316 s1 : deferred (context)
-- CHECK-NEXT:   318..320 s2 : deferred (context)
-- CHECK-NEXT:   327..344 bit_vector'("10") : deferred (context)
-- CHECK-NEXT:   338..344 ("10") : deferred (context)
-- CHECK-NEXT:   339..343 "10" : deferred (context)
-- CHECK-NEXT:   350..364 pv(((v1, v2))) : procedure via work.tg(a).pv
-- CHECK-NEXT:   353..363 ((v1, v2)) : std.standard.bit_vector
-- CHECK-NEXT:   354..362 (v1, v2) : std.standard.bit_vector
-- CHECK-NEXT:   355..357 v1 : std.standard.bit
-- CHECK-NEXT:   359..361 v2 : std.standard.bit
-- CHECK-NEXT:   370..384 ps(((s1, s2))) : procedure via work.tg(a).ps
-- CHECK-NEXT:   373..383 ((s1, s2)) : std.standard.bit_vector
-- CHECK-NEXT:   374..382 (s1, s2) : std.standard.bit_vector
-- CHECK-NEXT:   375..377 s1 : std.standard.bit
-- CHECK-NEXT:   379..381 s2 : std.standard.bit
-- CHECK-NEXT:   413..423 ((s1, s2)) : deferred (context)
-- CHECK-NEXT:   414..422 (s1, s2) : deferred (context)
-- CHECK-NEXT:   415..417 s1 : deferred (context)
-- CHECK-NEXT:   419..421 s2 : deferred (context)
-- CHECK-NEXT:   427..444 bit_vector'("01") : deferred (context)
-- CHECK-NEXT:   438..444 ("01") : deferred (context)
-- CHECK-NEXT:   439..443 "01" : deferred (context)
-- CHECK-NEXT: t.vhd:274..306: error[DT0335]: the target of a variable assignment must be a name of a variable (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:311..345: error[DT0335]: the target of a signal assignment must be a name of a signal (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:353..363: error[DT0341]: the actual for variable parameter v must be a name of a variable (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:373..383: error[DT0341]: the actual for signal parameter v must be a name of a signal (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:413..445: error[DT0335]: the target of a signal assignment must be a name of a signal (LRM 10.5.2.1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity tg is end;
architecture a of tg is
  signal s1, s2 : bit;
  procedure pv (variable v : out bit_vector(0 to 1)) is begin v := "10"; end;
  procedure ps (signal v : out bit_vector(0 to 1)) is begin v <= "10"; end;
begin
  process
    variable v1, v2 : bit;
  begin
    ((v1, v2)) := bit_vector'("10");
    (((s1, s2))) <= bit_vector'("10");
    pv(((v1, v2)));
    ps(((s1, s2)));
    wait;
  end process;
  ((s1, s2)) <= bit_vector'("01");
end;
