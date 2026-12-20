-- Front-end predictor: gshare for direction, a direct-mapped branch target
-- buffer for targets and a return address stack for returns.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library bp_lib;
use bp_lib.bp_pkg.all;

entity bp_top is
  generic (
    INDEX_BITS : positive := 8;
    HIST_BITS  : positive := 6;
    BTB_BITS   : positive := 4;
    RAS_DEPTH  : positive := 4
  );
  port (
    clk          : in  std_ulogic;
    -- prediction for the instruction at pc
    pc           : in  pc_t;
    kind         : in  kind_t;
    pred_taken   : out boolean;
    pred_target  : out pc_t;
    pred_index   : out natural;
    -- resolution of the same instruction
    resolve      : in  std_ulogic;
    res_index    : in  natural;
    res_taken    : in  boolean;
    res_target   : in  pc_t;
    ras_under    : out natural
  );
end entity bp_top;

architecture structural of bp_top is
  signal dir_taken : boolean;
  signal ras_top   : pc_t;
  signal push, pop : std_ulogic;
  signal dir_train : std_ulogic;
  signal btb       : btb_array(0 to 2 ** BTB_BITS - 1) := (others => EMPTY_BTB);

  function slot(p : pc_t) return natural is
  begin
    return to_integer(p(BTB_BITS + 1 downto 2));
  end function slot;

  function tag(p : pc_t) return natural is
  begin
    return to_integer(p(p'high downto BTB_BITS + 2));
  end function tag;
begin
  direction : entity bp_lib.gshare
    generic map (INDEX_BITS => INDEX_BITS, HIST_BITS => HIST_BITS)
    port map (clk => clk, pc => pc, taken => dir_taken, index => pred_index,
              update => dir_train, update_index => res_index, outcome => res_taken);

  returns : entity bp_lib.ras
    generic map (DEPTH => RAS_DEPTH)
    port map (clk => clk, push => push, pop => pop, push_addr => pc + 4, top => ras_top,
              underflows => ras_under);

  dir_train <= resolve when kind = k_branch else '0';
  push      <= resolve when kind = k_call else '0';
  pop       <= resolve when kind = k_ret else '0';

  predict : process (all) is
    variable entry : btb_entry_t;
  begin
    entry := btb(slot(pc));
    pred_target <= pc + 4;
    case kind is
      when k_other =>
        pred_taken <= false;
      when k_branch =>
        pred_taken <= dir_taken;
        if dir_taken and entry.valid and entry.tag = tag(pc) then
          pred_target <= entry.target;
        end if;
      when k_jump | k_call =>
        pred_taken <= true;
        if entry.valid and entry.tag = tag(pc) then
          pred_target <= entry.target;
        end if;
      when k_ret =>
        pred_taken  <= true;
        pred_target <= ras_top;
    end case;
  end process predict;

  learn_targets : process (clk) is
  begin
    if rising_edge(clk) and resolve = '1' and res_taken
       and (kind = k_branch or kind = k_jump or kind = k_call) then
      btb(slot(pc)) <= (valid => true, tag => tag(pc), target => res_target);
    end if;
  end process learn_targets;
end architecture structural;
