import { useState, useEffect } from 'react';
import axios from 'axios';
import { Database, Search, Trash2, Activity, Play, Zap } from 'lucide-react';

export default function App() {
  const [memories, setMemories] = useState([]);
  const [namespace, setNamespace] = useState('hn_ai_m3');
  const [loading, setLoading] = useState(false);
  
  const [spiderSeed, setSpiderSeed] = useState('https://news.ycombinator.com');
  const [spiderKeyword, setSpiderKeyword] = useState('AI');
  const [searchQuery, setSearchQuery] = useState('');

  useEffect(() => {
    fetchMemories();
  }, [namespace]);

  const fetchMemories = async () => {
    setLoading(true);
    try {
      const res = await axios.get(`/api/memories?namespace=${namespace}&limit=50`);
      setMemories(res.data.results || []);
    } catch (e) {
      console.error(e);
    }
    setLoading(false);
  };

  const executeSearch = async () => {
    if (!searchQuery) return fetchMemories();
    setLoading(true);
    try {
      const res = await axios.get(`/api/search?namespace=${namespace}&query=${encodeURIComponent(searchQuery)}&top_k=5`);
      setMemories(res.data.results || []);
    } catch (e) {
      console.error(e);
    }
    setLoading(false);
  };

  const deleteMemory = async (id) => {
    try {
      await axios.delete(`/api/memories/${id}?namespace=${namespace}`);
      setMemories(memories.filter(m => m.id !== id));
    } catch (e) {
      console.error(e);
    }
  };

  const launchSpider = async () => {
    try {
      await axios.post('/api/spider', {
        seed: spiderSeed,
        keyword: spiderKeyword,
        namespace: namespace
      });
      alert('Spider Swarm Launched!');
    } catch (e) {
      console.error(e);
    }
  };

  return (
    <div className="min-h-screen bg-[#09090b] text-white p-8 font-sans">
      <header className="mb-10 flex justify-between items-center border-b border-gray-800 pb-6">
        <div>
          <h1 className="text-3xl font-bold bg-gradient-to-r from-blue-400 to-purple-500 bg-clip-text text-transparent flex items-center gap-3">
            <Activity className="text-blue-400" />
            Sovereign Swarm Control
          </h1>
          <p className="text-gray-400 mt-2">Manage your autonomous intelligence network</p>
        </div>
      </header>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
        
        {/* Control Panel Column */}
        <div className="lg:col-span-1 space-y-6">
          {/* Launch Control Panel */}
          <div className="bg-gray-900 border border-gray-800 rounded-xl p-6 shadow-2xl">
            <h2 className="text-xl font-semibold mb-6 flex items-center gap-2">
              <Play size={20} className="text-green-400" /> Launch Spiders
            </h2>
            <div className="space-y-4">
              <div>
                <label className="block text-sm text-gray-400 mb-1">Seed URL</label>
                <input 
                  type="text" 
                  value={spiderSeed} 
                  onChange={e => setSpiderSeed(e.target.value)}
                  className="w-full bg-gray-950 border border-gray-800 rounded px-3 py-2 text-sm focus:outline-none focus:border-blue-500"
                />
              </div>
              <div>
                <label className="block text-sm text-gray-400 mb-1">Target Keyword</label>
                <input 
                  type="text" 
                  value={spiderKeyword} 
                  onChange={e => setSpiderKeyword(e.target.value)}
                  className="w-full bg-gray-950 border border-gray-800 rounded px-3 py-2 text-sm focus:outline-none focus:border-blue-500"
                />
              </div>
              <div>
                <label className="block text-sm text-gray-400 mb-1">Target Namespace</label>
                <input 
                  type="text" 
                  value={namespace} 
                  onChange={e => setNamespace(e.target.value)}
                  className="w-full bg-gray-950 border border-gray-800 rounded px-3 py-2 text-sm focus:outline-none focus:border-blue-500"
                />
              </div>
              <button 
                onClick={launchSpider}
                className="w-full mt-4 bg-blue-600 hover:bg-blue-500 text-white font-medium py-2 px-4 rounded transition-colors flex items-center justify-center gap-2"
              >
                <Activity size={18} /> Deploy Swarm
              </button>
            </div>
          </div>
          
          {/* Semantic Search Panel */}
          <div className="bg-gray-900 border border-gray-800 rounded-xl p-6 shadow-2xl">
            <h2 className="text-xl font-semibold mb-4 flex items-center gap-2">
              <Search size={20} className="text-blue-400" /> Semantic Search
            </h2>
            <div className="flex gap-2">
              <input 
                type="text" 
                placeholder="Search Qdrant Vector DB..."
                value={searchQuery} 
                onChange={e => setSearchQuery(e.target.value)}
                onKeyDown={e => e.key === 'Enter' && executeSearch()}
                className="flex-1 bg-gray-950 border border-gray-800 rounded px-3 py-2 text-sm focus:outline-none focus:border-blue-500"
              />
              <button 
                onClick={executeSearch}
                className="bg-purple-600 hover:bg-purple-500 px-4 py-2 rounded text-sm font-medium transition-colors"
              >
                Search
              </button>
            </div>
          </div>
        </div>

        {/* Memory Review & Manage Panel */}
        <div className="lg:col-span-2 bg-gray-900 border border-gray-800 rounded-xl p-6 shadow-2xl flex flex-col h-[75vh]">
          <div className="flex justify-between items-center mb-6">
            <h2 className="text-xl font-semibold flex items-center gap-2">
              <Database size={20} className="text-purple-400" /> Intelligence Memory Bank
            </h2>
            <button 
              onClick={() => { setSearchQuery(''); fetchMemories(); }} 
              className="text-sm bg-gray-800 hover:bg-gray-700 px-3 py-1.5 rounded transition-colors"
            >
              Refresh All
            </button>
          </div>
          
          <div className="flex-1 overflow-y-auto pr-2 space-y-4 custom-scrollbar">
            {loading ? (
              <div className="text-center text-gray-500 py-10">Loading memories...</div>
            ) : memories.length === 0 ? (
              <div className="text-center text-gray-500 py-10">No intelligence found in this namespace.</div>
            ) : (
              memories.map((mem) => (
                <div key={mem.id || mem.content} className="bg-gray-950 border border-gray-800 rounded-lg p-5 hover:border-gray-700 transition-colors group relative">
                  {mem.rank && (
                    <div className="absolute -top-3 -left-3 bg-purple-600 text-xs font-bold px-2 py-1 rounded-full flex items-center gap-1 shadow-lg">
                      <Zap size={12} /> Rank #{mem.rank}
                    </div>
                  )}
                  <div className="flex justify-between items-start mb-3 mt-1">
                    <div className="text-xs text-purple-400 font-mono bg-purple-900/30 px-2 py-1 rounded break-all max-w-[80%]">
                      ID: {mem.id || 'Semantically Retrieved'}
                    </div>
                    {mem.id && (
                      <button 
                        onClick={() => deleteMemory(mem.id)}
                        className="text-gray-500 hover:text-red-400 opacity-0 group-hover:opacity-100 transition-all"
                        title="Purge Memory"
                      >
                        <Trash2 size={16} />
                      </button>
                    )}
                  </div>
                  <p className="text-gray-300 text-sm leading-relaxed whitespace-pre-wrap">
                    {mem.content}
                  </p>
                  <div className="mt-4 flex gap-4 text-xs text-gray-500 flex-wrap">
                    <span>Source: {mem.source || mem.namespace || 'sov-data-cli'}</span>
                    {mem.access_count !== undefined && <span>Hits: {mem.access_count}</span>}
                    {mem.created_at && <span>Date: {new Date(mem.created_at * 1000).toLocaleString()}</span>}
                  </div>
                </div>
              ))
            )}
          </div>
        </div>

      </div>
    </div>
  );
}
