def at_least($hits; $total):
  .count > 0 and .covered * $total >= .count * $hits;

.data[0].totals |
if $workspace == "research" then
  (.lines | at_least(632; 689)) and (.branches | at_least(106; 137))
elif $workspace == "server" then
  (.lines | at_least(297; 327)) and (.branches | at_least(53; 62))
else false end
