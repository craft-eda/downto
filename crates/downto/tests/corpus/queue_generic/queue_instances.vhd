-- Element types and image functions for the queue instances, and the
-- instances themselves.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package queue_types is
  constant DATA_WIDTH : positive := 16;
  subtype word_t is std_ulogic_vector(DATA_WIDTH - 1 downto 0);

  type beat_t is record
    data : word_t;
    last : boolean;
    user : natural range 0 to 7;
  end record beat_t;

  constant IDLE_BEAT : beat_t := (data => (others => '0'), last => false, user => 0);

  function int_image (i : integer) return string;
  function word_image (w : word_t) return string;
  function beat_image (b : beat_t) return string;
end package queue_types;

package body queue_types is
  function int_image (i : integer) return string is
  begin
    return integer'image(i);
  end function int_image;

  function word_image (w : word_t) return string is
  begin
    return "x" & to_hstring(w);
  end function word_image;

  function beat_image (b : beat_t) return string is
    constant tail : string := "/u" & integer'image(b.user);
  begin
    if b.last then
      return word_image(b.data) & tail & "/L";
    else
      return word_image(b.data) & tail;
    end if;
  end function beat_image;
end package body queue_types;

library verif_lib;
use verif_lib.queue_types.all;

package int_queue_pkg is new verif_lib.queue_gpkg
  generic map (element_t => integer, image => int_image);

library ieee;
use ieee.std_logic_1164.all;
library verif_lib;
use verif_lib.queue_types.all;

package word_queue_pkg is new verif_lib.queue_gpkg
  generic map (element_t => word_t, image => word_image, CAPACITY => 64);

library verif_lib;
use verif_lib.queue_types.all;

package beat_queue_pkg is new verif_lib.queue_gpkg
  generic map (element_t => beat_t, image => beat_image, CAPACITY => 0);
