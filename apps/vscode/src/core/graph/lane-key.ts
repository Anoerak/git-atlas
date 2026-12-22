export const LANE_KEY_LENGTH = 10

// What a lane segment remembers of the commit it heads for; short, so the graph payload stays small.
export const laneKey = (hash: string): string => hash.slice(0, LANE_KEY_LENGTH)
