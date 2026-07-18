import Grid
import PuzzleEntity
import Utils
import BlockGroup
import GridUtils

import random

class Solver:
    grid = Grid.Grid()
    numEnds = 1
    endsVisited = 0
    vis = {}
    solutions = []

    def __init__(self, seed = None):
        if seed != None:
            random.seed(seed)

    def seed(self, see):
        random.seed(see)


    def regionPruningValidation(self, region):
        cancels = GridUtils.getActiveSymbols(PuzzleEntity.Cancel, self.grid)
        if len(Utils.intersection(cancels, region)):
            return False
        
        return len(GridUtils.validateRegionNoRecur(self.grid,region))
    
    def path(self, src: Utils.point, prev: Utils.point, numsol = 1):
        if len(self.solutions) >= numsol:
            return
        
        landmark = self.grid.get(src)

        reachedEndInCurStep = False
        if Utils.instanceof(landmark, PuzzleEntity.Endpoint):
            if not landmark.isStart:
                reachedEndInCurStep = True
                self.endsVisited += 1
                self.grid.setLine(src, 1)
                if GridUtils.validate(self.grid):
                    self.vis[src] = prev
                    solution = []
                    now = src
                    while now in self.vis and self.vis[now] != now:
                        next = self.vis[now]
                        solution.append(now)
                        solution.append(((now[0] + next[0]) // 2, (now[1] + next[1]) // 2))
                        now = next
                    
                    solution.append(now)
                    solution.reverse()
                    self.solutions.append(solution)

                    self.vis.pop(src)
                
                self.grid.setLine(src, 0)

                if self.numEnds == 1 or self.endsVisited >= self.numEnds:
                    self.endsVisited -= 1
                    return
                

        


        self.vis[src] = prev
        self.grid.setLine(src, 1)

        offset = random.randint(0, 3)

        for dd in range(4):
            d = (dd + offset) % 4
            next = (src[0] + 2 * Utils.dx[d], src[1] + 2 * Utils.dy[d])
            hit = (src[0] + Utils.dx[d], src[1] + Utils.dy[d])

            if not self.grid.inBounds(next):
                continue
            if not (self.grid.isPathable(next[0], next[1])):
                continue
            if next in self.vis:
                continue
            if (self.grid.get(next).hasLine) != 0:
                continue
            if not self.grid.inBounds(hit):
                continue
            if not (self.grid.isPathable(hit[0], hit[1])):
                continue
            if hit in self.vis:
                continue
            if (self.grid.get(hit).hasLine) != 0:
                continue
            
            self.grid.setLine(hit, 1)
            self.path(next, src, numsol)
            self.grid.setLine(hit, 0)
            if len(self.solutions) >= numsol:
                break
        
        self.vis.pop(src)
        self.grid.setLine(src, 0)
        if reachedEndInCurStep:
            self.endsVisited -= 1

    def solve(self, numsol = 1):
        self.solutions.clear()
        self.numEnds = 0
        self.endsVisited = 0

        endsnstarts = GridUtils.getSymbols(self.grid, PuzzleEntity.Endpoint)
        for i in endsnstarts:

            if not self.grid.get(i).isStart:
                self.numEnds += 1
                continue
            
            self.vis.clear()
            self.vis[i] = i
            self.path(i, i, numsol)
            if len(self.solutions) >= numsol:
                break

    def apply(self, x):
        if x < 0 or x >= len(self.solutions):
            return

        self.grid.drawPath(self.solutions[x], 1)