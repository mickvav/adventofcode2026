#!/bin/bash
commands=`cat input.txt`
# commands="obbvb"
cmd=" "
i=0
pos=0
declare -A ltrpos
ltrpos[r]=0
ltrpos[o]=1
ltrpos[y]=2
ltrpos[g]=3
ltrpos[b]=4
ltrpos[v]=5
declare -A freq
freq[r]=0
freq[o]=0
freq[y]=0
freq[g]=0
freq[b]=0
freq[v]=0
while [ "${cmd}" != "" ]; do
	cmd=${commands:$i:1}
	echo $cmd
	posm6=$((pos%6))
	posn6=$(((pos/6)*6))
	if [ ! "$cmd" = "" ]; then
		freq[$cmd]=$((freq[$cmd] + 1))
		ltp=${ltrpos[$cmd]}
		if [ "${ltp}" = "${posm6}" ]; then
			pos=$((pos+6))
		elif [ "${ltp}" -gt "${posm6}" ]; then
			pos=$((posn6 + ltp))
		else
			pos=$((posn6 + 6 + ltp))
		fi
	fi
	i=$((i+1))
done
echo $pos
echo "r: ${freq[r]}"
echo "o: ${freq[o]}"
echo "y: ${freq[y]}"
echo "g: ${freq[g]}"
echo "b: ${freq[b]}"
echo "v: ${freq[v]}"
## I don't have "y"!!!
echo $((6*freq[r] + 5 + 6*(freq[v]-1) + 5 + 6*(freq[b]-1) + 5 + 6*(freq[g]-1)+ 4 + 6*(freq[o]-1)))
