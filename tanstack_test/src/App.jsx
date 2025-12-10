import {QueryClient, QueryClientProvider, useQuery, useQueryClient} from '@tanstack/react-query'

 const queryClient = new QueryClient();
 async function getter(){
  const data = await fetch ("https://jsonplaceholder.typicode.com/posts/posts/")
  const response = await data.json();
  return response ;
 }
function App() {
   
  return <QueryClientProvider query={queryClient}>
    <Posts />
  </QueryClientProvider>
}

function Posts(){
  const queryClient = useQueryClient();
  const query = useQuery({queryKey:['posts'], queryFn:getter})
}

export default App
