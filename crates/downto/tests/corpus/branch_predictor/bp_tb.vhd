-- Replays a synthetic instruction trace (loops, an alternating branch,
-- nested calls and a recursion deeper than the return stack) and checks
-- every prediction against a behavioural reference of the same design.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library bp_lib;
use bp_lib.bp_pkg.all;

entity bp_tb is
  generic (
    OUTER      : positive := 20;
    INDEX_BITS : positive := 8;
    HIST_BITS  : positive := 6;
    RAS_DEPTH  : positive := 4
  );
end entity bp_tb;

architecture sim of bp_tb is
  constant BTB_BITS : positive := 4;

  signal clk         : std_ulogic := '0';
  signal pc          : pc_t := (others => '0');
  signal kind        : kind_t := k_other;
  signal pred_taken  : boolean;
  signal pred_target : pc_t;
  signal pred_index  : natural;
  signal resolve     : std_ulogic := '0';
  signal res_index   : natural := 0;
  signal res_taken   : boolean := false;
  signal res_target  : pc_t := (others => '0');
  signal ras_under   : natural;
begin
  dut : entity bp_lib.bp_top
    generic map (INDEX_BITS => INDEX_BITS, HIST_BITS => HIST_BITS, BTB_BITS => BTB_BITS,
                 RAS_DEPTH => RAS_DEPTH)
    port map (clk => clk, pc => pc, kind => kind, pred_taken => pred_taken,
              pred_target => pred_target, pred_index => pred_index, resolve => resolve,
              res_index => res_index, res_taken => res_taken, res_target => res_target,
              ras_under => ras_under);

  trace : process is
    -- Reference state.
    variable pht     : pht_array(0 to 2 ** INDEX_BITS - 1) := (others => weak_not_taken);
    variable history : unsigned(HIST_BITS - 1 downto 0) := (others => '0');
    variable btb     : btb_array(0 to 2 ** BTB_BITS - 1) := (others => EMPTY_BTB);
    variable stack   : pc_array(0 to RAS_DEPTH - 1) := (others => (others => '0'));
    variable ptr     : natural := 0;
    variable fill    : natural := 0;
    variable under   : natural := 0;
    -- Statistics.
    variable branches, correct, steps : natural := 0;

    procedure expect(constant p : in pc_t; constant k : in kind_t;
                     variable taken : out boolean; variable target : out pc_t) is
      constant slot : natural := to_integer(p(BTB_BITS + 1 downto 2));
      constant tag  : natural := to_integer(p(p'high downto BTB_BITS + 2));
      variable hit  : boolean;
    begin
      hit := btb(slot).valid and btb(slot).tag = tag;
      target := p + 4;
      taken  := false;
      case k is
        when k_other => null;
        when k_branch =>
          taken := predicts_taken(pht(gshare_index(p, history, INDEX_BITS)));
          if taken and hit then
            target := btb(slot).target;
          end if;
        when k_jump | k_call =>
          taken := true;
          if hit then
            target := btb(slot).target;
          end if;
        when k_ret =>
          taken := true;
          if fill > 0 then
            target := stack((ptr + RAS_DEPTH - 1) mod RAS_DEPTH);
          else
            target := (others => '0');
          end if;
      end case;
    end procedure expect;

    procedure learn(constant p : in pc_t; constant k : in kind_t;
                    constant taken : in boolean; constant target : in pc_t) is
      constant slot : natural := to_integer(p(BTB_BITS + 1 downto 2));
      variable idx  : natural;
      variable outcome_bit : std_ulogic;
    begin
      case k is
        when k_branch =>
          idx := gshare_index(p, history, INDEX_BITS);
          pht(idx) := train(pht(idx), taken);
          outcome_bit := '1' when taken else '0';
          history := history(HIST_BITS - 2 downto 0) & outcome_bit;
        when k_call =>
          stack(ptr) := p + 4;
          ptr := (ptr + 1) mod RAS_DEPTH;
          fill := fill + 1 when fill < RAS_DEPTH else RAS_DEPTH;
        when k_ret =>
          if fill = 0 then
            under := under + 1;
          else
            ptr := (ptr + RAS_DEPTH - 1) mod RAS_DEPTH;
            fill := fill - 1;
          end if;
        when others => null;
      end case;
      if taken and (k = k_branch or k = k_jump or k = k_call) then
        btb(slot) := (valid => true, tag => to_integer(p(p'high downto BTB_BITS + 2)),
                      target => target);
      end if;
    end procedure learn;

    procedure step(constant address : in natural;
                   constant k       : in kind_t;
                   constant taken   : in boolean := false;
                   constant target  : in natural := 0) is
      constant p : pc_t := to_unsigned(address, pc_t'length);
      variable want_taken  : boolean;
      variable want_target : pc_t;
    begin
      pc   <= p;
      kind <= k;
      wait for 1 ns;
      expect(p, k, want_taken, want_target);
      assert pred_taken = want_taken
        report "direction at " & to_hstring(p) & " (" & kind_t'image(k) & ")"
        severity failure;
      assert pred_target = want_target
        report "target at " & to_hstring(p) & ": " & to_hstring(pred_target) & " /= "
          & to_hstring(want_target)
        severity failure;
      if k = k_branch then
        branches := branches + 1;
        if pred_taken = taken then
          correct := correct + 1;
        end if;
      end if;
      steps := steps + 1;
      res_index  <= pred_index;
      res_taken  <= taken;
      res_target <= to_unsigned(target, pc_t'length);
      resolve    <= '1';
      wait for 4 ns;
      clk <= '1';
      wait for 5 ns;
      clk     <= '0';
      resolve <= '0';
      learn(p, k, taken, to_unsigned(target, pc_t'length));
    end procedure step;

    procedure recurse(constant depth : in natural) is
    begin
      step(16#0600#, k_branch, taken => depth = 0, target => 16#0610#);
      if depth > 0 then
        step(16#0604#, k_call, true, 16#0600#);
        recurse(depth - 1);
      end if;
      step(16#0610#, k_ret, true, 16#0608#);
    end procedure recurse;
  begin
    wait for 10 ns;
    -- A return with an empty stack.
    step(16#0010#, k_ret, true, 16#0014#);
    assert ras_under = 1 severity failure;

    program : for rnd in 1 to OUTER loop
      inner : for i in 1 to 8 loop
        step(16#0100#, k_other);
        step(16#0104#, k_branch, taken => i /= 8, target => 16#0100#);
      end loop inner;
      step(16#0140#, k_branch, rnd mod 2 = 0, 16#0160#);
      step(16#0180#, k_call, true, 16#0400#);
      step(16#0400#, k_call, true, 16#0500#);
      step(16#0500#, k_ret, true, 16#0404#);
      step(16#0404#, k_ret, true, 16#0184#);
      if rnd mod 5 = 0 then
        step(16#0188#, k_call, true, 16#0600#);
        recurse(RAS_DEPTH + 1);
        step(16#0610#, k_ret, true, 16#018C#);
      end if;
      next program when rnd = OUTER;
      step(16#0190#, k_jump, true, 16#0100#);
    end loop program;

    report "steps " & integer'image(steps) & ", branch direction "
      & integer'image(correct) & "/" & integer'image(branches) & " correct";
    assert correct * 10 >= branches * 7 report "predictor accuracy too low" severity failure;
    assert ras_under = under severity failure;
    report "branch_predictor: PASS";
    -- Let the last clock edge settle.
    wait for 10 ns;
    std.env.finish;
  end process trace;
end architecture sim;
