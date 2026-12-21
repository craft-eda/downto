-- Declarations that are elaborated only in some circumstances are left to
-- that elaboration: those of a generate statement body whose condition
-- is false or whose range is null (LRM 14.5.3), of a subprogram that is
-- never called (14.6), and the default expressions of generics, ports and
-- parameters that are always associated (6.5.6.2, 6.5.6.3, 14.3.3.1),
-- to which 14.4.2.5 does not apply. Evaluation defers them and reports
-- nothing. Run alone, the false if generate elaborates in both reference
-- tools; NVC 1.23.1 rejects the null for generate and the unused generic
-- default, which GHDL 6.1.0 accepts with a warning, and both reject the
-- unused port default.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.cfg package t.vhd
-- CHECK-NEXT:   constant work.cfg.use_cache = false
-- CHECK-NEXT:   constant work.cfg.cache_size = 0
-- CHECK-NEXT: work.cfg package body t.vhd
-- CHECK-NEXT:   constant work.cfg(body).f.never : deferred (subprogram)
-- CHECK-NEXT: work.sub entity t.vhd
-- CHECK-NEXT: work.sub(a) architecture t.vhd
-- CHECK-NEXT: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT:   constant work.top(rtl).g1.alternative#1.idx_hi : deferred (generate)
-- CHECK-NEXT:   constant work.top(rtl).g2.last : deferred (generate)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package cfg is
  constant use_cache : boolean := false;
  constant cache_size : natural := 0;
  function f (x : integer := -1) return integer;
end package;
package body cfg is
  function f (x : integer := -1) return integer is
    constant never : natural := -1;
    variable v : natural := -2;
  begin
    return x;
  end function;
end package body;
use work.cfg.all;
entity sub is
  generic (g : natural := -1);
  port (p : in natural := -1);
end entity;
architecture a of sub is
begin
end architecture;
use work.cfg.all;
entity top is
end entity;
architecture rtl of top is
  signal s : natural := 3;
begin
  u : entity work.sub generic map (g => 3) port map (p => s);
  g1 : if use_cache generate
    constant idx_hi : natural := cache_size - 1;
    signal t : natural := cache_size - 1;
  begin
    process is
      variable w : natural := cache_size - 1;
    begin
      wait;
    end process;
  end generate;
  g2 : for i in 1 to cache_size generate
    constant last : natural := cache_size - 1;
  begin
  end generate;
end architecture;
